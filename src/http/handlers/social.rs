use laravel::auth::Auth;
use laravel::auth::social::{self, Provider};
use laravel::prelude::*;

use crate::actions::{applications, tenancy};
use crate::http::handlers::{join_offer_completions, login};
use crate::models::{Application, Invitation, JoinOffer, User};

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

    if let Some(user) = tenancy::user_for_provider(provider.as_str(), &profile.id).await? {
        auth.login(&user).await?;
        return Ok(after_provider_login(&session));
    }

    if session.get::<i64>("join_offer_id").is_some() {
        let Some(user) = user_for_join_offer(&session, provider.as_str(), &profile).await? else {
            return Ok(redirect!(login::show));
        };
        auth.login(&user).await?;
        return Ok(redirect!(join_offer_completions::show));
    }

    let invitation_id: Option<i64> = session.get("invitation_id");
    if let Some(invitation_id) = invitation_id
        && let Some(invitation) = Invitation::query().find(invitation_id).await?
        && invitation.is_pending()
    {
        let name = display_name(&profile);
        let user = tenancy::create_user_from_invitation(&invitation, provider.as_str(), &profile.id, name).await?;
        auth.login(&user).await?;
        return Ok(redirect!(crate::http::handlers::invitations::show, invitation));
    }

    if let Some(user) = tenancy::link_operator(
        provider.as_str(),
        &profile.id,
        profile.verified_email(),
        profile.nickname.as_deref(),
    )
    .await?
    {
        auth.login(&user).await?;
        return Ok(after_login(&session));
    }

    Ok(redirect!(login::show))
}

fn after_provider_login(session: &Session) -> Redirect {
    if session.get::<i64>("join_offer_id").is_some() {
        redirect!(join_offer_completions::show)
    } else {
        after_login(session)
    }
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

fn after_login(session: &Session) -> Redirect {
    if session.get::<i64>("invitation_id").is_some() {
        Redirect::to("/invitations")
    } else {
        redirect!(crate::http::handlers::teams::index)
    }
}
