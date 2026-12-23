use laravel::prelude::*;
use laravel::validation::ValidRequest;

use crate::actions::tenancy;
use crate::models::{Team, TeamRoleName, User};

#[laravel::input]
#[validate(authenticated)]
pub struct RoleChange {
    #[validate(required)]
    role_name: TeamRoleName,
}

pub async fn index(user: Authenticated<User>, request: Request) -> laravel::Result<Response> {
    let Some(team_id) = laravel::context::get::<i64>("team_id") else {
        laravel::abort!(404);
    };
    if !tenancy::can_view_roster(&user, team_id).await? {
        laravel::abort!(403);
    }

    let people = tenancy::roster(team_id).await?;
    let can_administer = tenancy::live_role(&user, team_id).await? == Some(TeamRoleName::Director);
    let fragment = view("memberships.list", data! { people, can_administer });
    if request.header("hx-request").is_some() {
        return Ok(fragment.into_response());
    }

    Ok(view("memberships.index", data! { people, can_administer }).into_response())
}

pub async fn update(
    user: Authenticated<User>,
    member: User,
    input: ValidRequest<RoleChange>,
) -> laravel::Result<Response> {
    let (input, request) = input.into_parts();
    let team = working_team().await?;
    tenancy::change_role(&user, &team, &member, input.role_name).await?;

    if request.header("hx-request").is_some() {
        return index(user, request).await;
    }

    Ok(redirect!(index).into_response())
}

pub async fn destroy(user: Authenticated<User>, member: User, request: Request) -> laravel::Result<Response> {
    let team = working_team().await?;
    tenancy::remove_membership(&user, &team, &member).await?;

    if request.header("hx-request").is_some() {
        return index(user, request).await;
    }

    Ok(redirect!(index).with("status", "Membership ended.").into_response())
}

async fn working_team() -> laravel::Result<Team> {
    let Some(id) = laravel::context::get::<i64>("team_id") else {
        laravel::abort!(404);
    };

    Team::query().find(id).await?.ok_or_else(|| laravel::abort(404))
}
