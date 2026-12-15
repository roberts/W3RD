use laravel::prelude::*;

use crate::actions::tenancy;
use crate::http::handlers::teams;
use crate::models::{Team, User};

pub async fn store(user: Authenticated<User>, session: Session) -> laravel::Result<Redirect> {
    let Some(id) = laravel::context::get::<i64>("team_id") else {
        laravel::abort!(404);
    };
    let team = Team::query().find(id).await?.ok_or_else(|| laravel::abort(404))?;
    tenancy::leave_team(&user, &team, &session).await?;

    Ok(redirect!(teams::index).with("status", "You left the team."))
}
