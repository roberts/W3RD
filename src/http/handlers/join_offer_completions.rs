use laravel::auth::Auth;
use laravel::prelude::*;
use laravel::validation::Valid;
use laravel::view::View;

use crate::actions::applications::{self, JoinOutcome};
use crate::actions::tenancy;
use crate::models::{Application, Invitation, JoinOffer, Team, User};
use crate::support::tenancy::TenantType;

#[laravel::input]
#[validate(authenticated)]
pub struct FinishJoin {
    name: Option<String>,
    slug: Option<String>,
}

pub async fn show(_user: Authenticated<User>, session: Session) -> laravel::Result<View> {
    let offer = load_offer(&session).await?;
    let sentence = if offer.is_live() {
        String::new()
    } else {
        applications::NEW_APPROVAL.to_owned()
    };
    let ready = offer.is_live();
    let founding = is_founding(&offer).await?;
    let finished = false;

    Ok(view("joins.result", data! { sentence, ready, finished, founding }))
}

pub async fn store(
    auth: Auth<User>,
    user: Authenticated<User>,
    session: Session,
    Valid(input): Valid<FinishJoin>,
) -> laravel::Result<View> {
    let offer = load_offer(&session).await?;
    let role = invited_role(&offer).await?;
    let outcome = if offer.invitation_id.is_some() {
        applications::finish_invitation(&user, offer.id, &session).await?
    } else {
        applications::finish_application(
            &user,
            offer.id,
            input.name.unwrap_or_default(),
            input.slug.unwrap_or_default(),
            &session,
        )
        .await?
    };
    let sentence = sentence(outcome, role.as_deref());
    if let Some(team) = joined_team(&offer).await? {
        let farm_host = laravel::context::get::<i64>("farm_team_id").is_some();
        let on_frens = tenancy::on_primary(&user).await?;
        if team.admin_host.is_none() && !farm_host && !on_frens && !tenancy::is_superadmin(&user) {
            let message = team
                .join_landing
                .clone()
                .filter(|value| !value.trim().is_empty())
                .unwrap_or_else(|| format!("You joined {}.", team.name));
            let detail = sentence;
            auth.logout().await?;
            return Ok(view("farms.joined", data! { team, message, detail }));
        }
    }
    let ready = false;
    let finished = true;
    let founding = false;

    Ok(view("joins.result", data! { sentence, ready, finished, founding }))
}

async fn joined_team(offer: &JoinOffer) -> laravel::Result<Option<Team>> {
    if let Some(application_id) = offer.application_id {
        let Some(application) = Application::query().find(application_id).await? else {
            return Ok(None);
        };
        return Team::query().find(application.team_id).await;
    }
    if let Some(invitation_id) = offer.invitation_id {
        let Some(invitation) = Invitation::query().find(invitation_id).await? else {
            return Ok(None);
        };
        return Team::query().find(invitation.team_id).await;
    }

    Ok(None)
}

async fn load_offer(session: &Session) -> laravel::Result<JoinOffer> {
    let offer_id = session.get::<i64>("join_offer_id").ok_or_else(|| laravel::abort(404))?;
    JoinOffer::query()
        .find(offer_id)
        .await?
        .ok_or_else(|| laravel::abort(404))
}

async fn is_founding(offer: &JoinOffer) -> laravel::Result<bool> {
    let Some(application_id) = offer.application_id else {
        return Ok(false);
    };
    let application = Application::query().find(application_id).await?;
    Ok(application.is_some_and(|application| application.tenant_type_at_approval == Some(TenantType::Founding)))
}

async fn invited_role(offer: &JoinOffer) -> laravel::Result<Option<String>> {
    let Some(invitation_id) = offer.invitation_id else {
        return Ok(None);
    };
    let invitation = Invitation::query().find(invitation_id).await?;
    Ok(invitation.map(|invitation| invitation.role_name.as_str().to_owned()))
}

fn sentence(outcome: JoinOutcome, role: Option<&str>) -> String {
    match outcome {
        JoinOutcome::MemberAdded => "The member role was added.".to_owned(),
        JoinOutcome::AlreadyBelongs | JoinOutcome::InvitationKept => "You already belong to this team.".to_owned(),
        JoinOutcome::Founded => "Your team was created.".to_owned(),
        JoinOutcome::FoundedAgain => "No second team was created.".to_owned(),
        JoinOutcome::PeriodEnded => applications::PERIOD_ENDED.to_owned(),
        JoinOutcome::NeedsApproval => applications::NEW_APPROVAL.to_owned(),
        JoinOutcome::InvitationAccepted => format!("You joined this team as {}.", role.unwrap_or("member")),
    }
}
