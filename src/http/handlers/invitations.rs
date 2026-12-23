use laravel::auth::Auth;
use laravel::prelude::*;
use laravel::validation::ValidRequest;
use laravel::view::View;

use crate::actions::tenancy;
use crate::models::{Invitation, InvitationPolicy, InvitationRole, Team, User};

#[laravel::input]
#[validate(authenticated)]
pub struct NewInvitation {
    #[validate(required, email, max_length(255))]
    email: String,
    #[validate(required)]
    role_name: InvitationRole,
}

pub async fn index(user: Authenticated<User>) -> laravel::Result<View> {
    user.authorize(InvitationPolicy::create, ()).await?;
    let invitations = Invitation::query_for_current()
        .order_by(Invitation::id.desc())
        .get()
        .await?;

    Ok(view("invitations.index", data! { invitations }))
}

pub async fn show(auth: Auth<User>, invitation: Invitation, session: Session) -> laravel::Result<Response> {
    if let Some(user) = auth.user().await?
        && tenancy::follow_item(
            &user,
            &session,
            &format!("invitation:{}", invitation.id),
            invitation.team_id,
        )
        .await?
    {
        return Ok(redirect!(show, &invitation).into_response());
    }
    if !invitation.is_pending() {
        laravel::abort!(404);
    }

    let team = Team::query()
        .find(invitation.team_id)
        .await?
        .ok_or_else(|| laravel::abort(404))?;
    if team.is_closed() {
        laravel::abort!(404);
    }

    session.put("invitation_id", invitation.id);
    let signed_in = auth.user().await?.is_some();

    Ok(view("invitations.show", data! { invitation, team, signed_in }).into_response())
}

pub async fn store(user: Authenticated<User>, input: ValidRequest<NewInvitation>) -> laravel::Result<Response> {
    let (input, request) = input.into_parts();
    user.authorize(InvitationPolicy::create, ()).await?;
    if !tenancy::on_crm() {
        laravel::abort!(404);
    }
    let Some(team) = current_team().await? else {
        laravel::abort!(404);
    };

    tenancy::invite(&user, &team, input.email, input.role_name).await?;

    if wants_fragment(&request) {
        let invitations = Invitation::query_for_current()
            .order_by(Invitation::id.desc())
            .get()
            .await?;
        return Ok(view("invitations.list", data! { invitations }).into_response());
    }

    Ok(redirect!(index).with("status", "Invitation sent.").into_response())
}

pub async fn destroy(user: Authenticated<User>, invitation: Invitation, request: Request) -> laravel::Result<Response> {
    user.authorize(InvitationPolicy::delete, &invitation).await?;
    tenancy::revoke_invitation(&user, invitation).await?;

    if wants_fragment(&request) {
        let invitations = Invitation::query_for_current()
            .order_by(Invitation::id.desc())
            .get()
            .await?;
        return Ok(view("invitations.list", data! { invitations }).into_response());
    }

    Ok(redirect!(index).with("status", "Invitation ended.").into_response())
}

async fn current_team() -> laravel::Result<Option<Team>> {
    let Some(id) = laravel::context::get::<i64>("team_id") else {
        return Ok(None);
    };

    Team::query().find(id).await
}

fn wants_fragment(request: &Request) -> bool {
    request.header("hx-request").is_some()
}
