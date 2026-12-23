use laravel::auth::Auth;
use laravel::auth::social::{self, Provider};
use laravel::prelude::*;

use crate::actions::tenancy::TeamMemory;
use crate::actions::{applications, tenancy};
use crate::http::handlers::{join_offer_completions, login};
use crate::models::{Application, EmailVerification, Enrollment, Invitation, JoinOffer, Team, User};

pub async fn redirect(Params(provider): Params<Provider>) -> laravel::Result<Redirect> {
    if provider != "x" {
        laravel::abort!(404);
    }

    social::redirect(provider)
}

pub async fn callback(
    auth: Auth<crate::models::User>,
    session: Session,
    Params(provider): Params<Provider>,
) -> laravel::Result<Redirect> {
    if provider != "x" {
        laravel::abort!(404);
    }

    let profile = match social::user(&provider).await {
        Ok(profile) => profile,
        Err(social::Error::Denied) => return Ok(redirect!(login::show)),
        Err(error) => return Err(error.into()),
    };

    let handle = profile.nickname.clone();
    if let Some(mut user) = tenancy::user_for_provider(provider.as_str(), &profile.id).await? {
        tenancy::claim_username(&mut user, handle.as_deref()).await?;
        auth.login(&user).await?;
        if session.get::<i64>("join_offer_id").is_some() {
            return Ok(redirect!(join_offer_completions::show));
        }
        return finish_session(&auth, &session, &user).await;
    }

    if session.get::<i64>("join_offer_id").is_some() {
        let Some(mut user) = user_for_join_offer(&session, provider.as_str(), &profile).await? else {
            return Ok(redirect!(login::show));
        };
        tenancy::claim_username(&mut user, handle.as_deref()).await?;
        auth.login(&user).await?;
        return Ok(redirect!(join_offer_completions::show));
    }

    let invitation_id: Option<i64> = session.get("invitation_id");
    if let Some(invitation_id) = invitation_id
        && let Some(invitation) = Invitation::query().find(invitation_id).await?
        && invitation.is_pending()
    {
        let name = display_name(&profile);
        let mut user = tenancy::create_user_from_invitation(&invitation, provider.as_str(), &profile.id, name).await?;
        tenancy::claim_username(&mut user, handle.as_deref()).await?;
        auth.login(&user).await?;
        return Ok(redirect!(crate::http::handlers::invitations::show, invitation));
    }

    if let Some(mut user) = tenancy::link_operator(
        provider.as_str(),
        &profile.id,
        profile.verified_email(),
        profile.nickname.as_deref(),
    )
    .await?
    {
        tenancy::claim_username(&mut user, handle.as_deref()).await?;
        auth.login(&user).await?;
        return finish_session(&auth, &session, &user).await;
    }

    if let Some(verification_id) = session.get::<i64>("email_verification_id")
        && let Some(mut verification) = EmailVerification::query().find(verification_id).await?
    {
        if verification.is_open()
            && verification.provider == provider.as_str()
            && verification.provider_id == profile.id
            && !email_taken(&verification.email, &profile.id).await?
        {
            let mut user = tenancy::create_user_from_provider(
                provider.as_str(),
                &profile.id,
                &verification.email,
                verification.name.clone(),
            )
            .await?;
            tenancy::claim_username(&mut user, handle.as_deref()).await?;
            let now = laravel::now();
            laravel::model::update!(verification { consumed_at: now }).await?;
            auth.login(&user).await?;
            return finish_session(&auth, &session, &user).await;
        }
        return Ok(redirect!(login::show));
    }

    if let Some(redirect) = admit_open_farm(&auth, &session, provider.as_str(), &profile).await? {
        return Ok(redirect);
    }

    Ok(redirect!(login::show))
}

async fn admit_open_farm(
    auth: &Auth<crate::models::User>,
    session: &Session,
    provider: &str,
    profile: &social::User,
) -> laravel::Result<Option<Redirect>> {
    let Some(farm_id) = laravel::context::get::<i64>("farm_team_id") else {
        return Ok(None);
    };
    let Some(farm) = Team::query().find(farm_id).await? else {
        return Ok(None);
    };
    let enrolling = farm.is_open() && farm.enrollment == Enrollment::Open;
    if !enrolling {
        if !farm.is_open() {
            return Ok(Some(Redirect::to("/")));
        }
        return Ok(None);
    }

    let Some(email) = profile.verified_email() else {
        session.put("pending_provider", provider.to_owned());
        session.put("pending_provider_id", profile.id.clone());
        session.put("pending_name", display_name(profile));
        if let Some(nickname) = profile.nickname.clone() {
            session.put("pending_nickname", nickname);
        }
        return Ok(Some(Redirect::to("/apply/email")));
    };
    if email_taken(email, &profile.id).await? {
        return Ok(Some(redirect!(login::show)));
    }

    let mut user = tenancy::create_user_from_provider(provider, &profile.id, email, display_name(profile)).await?;
    tenancy::claim_username(&mut user, profile.nickname.as_deref()).await?;
    auth.login(&user).await?;

    Ok(Some(finish_session(auth, session, &user).await?))
}

async fn email_taken(email: &str, provider_id: &str) -> laravel::Result<bool> {
    Ok(User::query()
        .filter(User::email.eq(email))
        .first()
        .await?
        .is_some_and(|user| user.provider_id.as_deref().is_some_and(|id| id != provider_id)))
}

async fn finish_session(auth: &Auth<crate::models::User>, session: &Session, user: &User) -> laravel::Result<Redirect> {
    if session.get::<i64>("invitation_id").is_some() {
        return Ok(Redirect::to("/invitations"));
    }
    crate::actions::enrollment::enroll(user).await?;
    if tenancy::on_crm() && !tenancy::is_superadmin(user) && !tenancy::on_primary(user).await? {
        auth.logout().await?;
        return Ok(Redirect::to("/"));
    }

    role_landing(session, user).await
}

async fn role_landing(session: &Session, user: &User) -> laravel::Result<Redirect> {
    if let Some(farm_id) = laravel::context::get::<i64>("farm_team_id")
        && matches!(
            tenancy::live_role(user, farm_id).await?,
            Some(crate::models::TeamRoleName::Director | crate::models::TeamRoleName::Member)
        )
    {
        session.remember(farm_id);
        return Ok(Redirect::to("/admin"));
    }

    if let Some(team_id) = session.get::<i64>("current_team_id")
        && matches!(
            tenancy::live_role(user, team_id).await?,
            Some(crate::models::TeamRoleName::Director | crate::models::TeamRoleName::Member)
        )
    {
        return Ok(Redirect::to("/admin"));
    }

    let mut admin_teams = Vec::new();
    for team in tenancy::open_teams_for(user).await? {
        if matches!(
            tenancy::live_role(user, team.id).await?,
            Some(crate::models::TeamRoleName::Director | crate::models::TeamRoleName::Member)
        ) {
            admin_teams.push(team);
        }
    }
    if admin_teams.len() == 1 {
        session.remember(admin_teams[0].id);
        return Ok(Redirect::to("/admin"));
    }
    if let Some(farm_id) = laravel::context::get::<i64>("farm_team_id")
        && tenancy::live_role(user, farm_id).await? == Some(crate::models::TeamRoleName::Intern)
    {
        return Ok(Redirect::to("/account"));
    }
    if admin_teams.len() > 1 {
        return Ok(Redirect::to("/account"));
    }
    if tenancy::open_teams_for(user).await?.len() != admin_teams.len() {
        return Ok(Redirect::to("/account"));
    }

    Ok(Redirect::to("/"))
}

fn display_name(profile: &social::User) -> String {
    profile
        .name
        .clone()
        .or(profile.nickname.clone())
        .unwrap_or_else(|| "Member".to_owned())
}

async fn user_for_join_offer(
    session: &Session,
    provider: &str,
    profile: &social::User,
) -> laravel::Result<Option<User>> {
    let Some(offer_id) = session.get::<i64>("join_offer_id") else {
        return Ok(None);
    };
    let Some(offer) = JoinOffer::query().find(offer_id).await? else {
        return Ok(None);
    };
    if !offer.is_live() {
        return Ok(None);
    }

    let name = display_name(profile);
    if let Some(application_id) = offer.application_id {
        let Some(application) = Application::query().find(application_id).await? else {
            return Ok(None);
        };
        return applications::account_for_join(&application.email, provider, &profile.id, name, offer.id).await;
    }

    if let Some(invitation_id) = offer.invitation_id {
        let Some(invitation) = Invitation::query().find(invitation_id).await? else {
            return Ok(None);
        };
        if !invitation.is_pending() {
            return Ok(None);
        }
        if let Some(existing) = User::query().filter(User::email.eq(&invitation.email)).first().await?
            && existing.provider_id.is_some()
            && existing.provider_id.as_deref() != Some(profile.id.as_str())
        {
            return Ok(None);
        }
        return Ok(Some(
            tenancy::create_user_from_invitation(&invitation, provider, &profile.id, name).await?,
        ));
    }

    Ok(None)
}
