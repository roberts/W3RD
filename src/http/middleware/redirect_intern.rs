use laravel::auth::Auth;
use laravel::http::{Next, middleware};
use laravel::prelude::*;

use crate::actions::tenancy;
use crate::models::{TeamRoleName, User};
use crate::support::tenancy::current_team_id;

#[middleware]
pub async fn redirect_intern(auth: Auth<User>, request: Request, next: Next) -> laravel::Result<Response> {
    let Some(user) = auth.user().await? else {
        return Ok(next.run(request).await);
    };
    let Some(team_id) = current_team_id() else {
        return Ok(next.run(request).await);
    };

    if tenancy::live_role(&user, team_id).await? == Some(TeamRoleName::Intern) {
        return Ok(Redirect::to("/account").into_response());
    }

    Ok(next.run(request).await)
}
