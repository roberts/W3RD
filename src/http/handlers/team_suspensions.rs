use laravel::prelude::*;
use laravel::view::View;

use crate::actions::tenancy;
use crate::models::{Team, User};

pub async fn index(_user: Authenticated<User>) -> laravel::Result<View> {
    let teams = Team::query().order_by(Team::name.asc()).get().await?;

    Ok(view("teams.admin.index", data! { teams }))
}

pub async fn show(user: Authenticated<User>, team: Team) -> laravel::Result<View> {
    let belongs = tenancy::live_role(&user, team.id).await?.is_some();
    let people = if belongs {
        tenancy::roster(team.id).await?
    } else {
        Vec::new()
    };
    let tenants = if belongs {
        crate::models::Tenant::query()
            .filter(crate::models::Tenant::team_id.eq(team.id))
            .order_by(crate::models::Tenant::name.asc())
            .get()
            .await?
    } else {
        Vec::new()
    };

    Ok(view("teams.admin.show", data! { team, belongs, people, tenants }))
}

pub async fn store(user: Authenticated<User>, team: Team) -> laravel::Result<Redirect> {
    let team = tenancy::pause_team(&user, team).await?;

    Ok(redirect!(show, &team).with("status", "Team paused."))
}

pub async fn destroy(user: Authenticated<User>, team: Team) -> laravel::Result<Redirect> {
    let team = tenancy::resume_team(&user, team).await?;

    Ok(redirect!(show, &team).with("status", "Team available."))
}
