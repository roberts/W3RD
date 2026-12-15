use laravel::prelude::*;

use crate::actions::tenancy;
use crate::http::handlers::teams;
use crate::models::{Invitation, User};

pub async fn store(user: Authenticated<User>, invitation: Invitation, session: Session) -> laravel::Result<Redirect> {
    tenancy::accept_invitation(&user, invitation.id, &session).await?;

    Ok(redirect!(teams::index).with("status", "You joined the team."))
}
