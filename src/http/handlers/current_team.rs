use laravel::prelude::*;

use crate::actions::tenancy;
use crate::http::handlers::teams;
use crate::models::User;

#[laravel::input]
#[validate(authenticated)]
pub struct SwitchTeam {
    #[validate(required)]
    team_id: i64,
}

pub async fn update(
    user: Authenticated<User>,
    session: Session,
    Valid(input): Valid<SwitchTeam>,
) -> laravel::Result<Redirect> {
    let team = tenancy::switch_team(&user, input.team_id, &session).await?;

    Ok(redirect!(teams::show, &team))
}
