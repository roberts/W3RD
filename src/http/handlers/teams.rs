use laravel::prelude::*;
use laravel::view::View;

use crate::actions::tenancy;
use crate::models::{Team, TeamPolicy, Tenant, User};

#[laravel::input]
#[validate(authenticated)]
pub struct NewTeam {
    #[validate(required, max_length(255))]
    name: String,
    #[transform(lowercase)]
    #[validate(required, alpha_dash, max_length(255))]
    slug: String,
}

#[laravel::input]
#[validate(authenticated)]
pub struct TeamChanges {
    #[validate(required, max_length(255))]
    name: String,
    #[transform(lowercase)]
    #[validate(required, alpha_dash, max_length(255))]
    slug: String,
    #[validate(max_length(255))]
    address: Option<String>,
}

#[laravel::auth::page(home)]
pub async fn index(_user: Authenticated<User>) -> laravel::Result<View> {
    let teams = Team::query_for_current().order_by(Team::name.asc()).get().await?;
    let tenant_count = match teams.first() {
        Some(team) => {
            Tenant::query()
                .filter(Tenant::team_id.eq(team.id) & Tenant::deleted_at.is_null())
                .count()
                .await?
        }
        None => 0,
    };

    Ok(view("teams.index", data! { teams, tenant_count }))
}

pub async fn create(_user: Authenticated<User>) -> View {
    view("teams.create", ())
}

pub async fn store(
    user: Authenticated<User>,
    session: Session,
    Valid(input): Valid<NewTeam>,
) -> laravel::Result<Redirect> {
    let team = tenancy::create_team(&user, input.name, input.slug, &session).await?;

    Ok(redirect!(show, &team).with("status", "Team created."))
}

pub async fn show(user: Authenticated<User>, team: Team) -> laravel::Result<View> {
    user.authorize(TeamPolicy::view, &team).await?;

    if team.is_closed() {
        let people = tenancy::roster(team.id).await?;
        let tenants = Tenant::query()
            .filter(Tenant::team_id.eq(team.id))
            .order_by(Tenant::name.asc())
            .get()
            .await?;
        let records = crate::models::TeamRecord::query()
            .filter(crate::models::TeamRecord::team_id.eq(team.id))
            .order_by(crate::models::TeamRecord::id.asc())
            .get()
            .await?;
        return Ok(view("teams.closed", data! { team, people, tenants, records }));
    }

    let tenant_count = Tenant::query()
        .filter(Tenant::team_id.eq(team.id) & Tenant::deleted_at.is_null())
        .count()
        .await?;

    Ok(view("teams.show", data! { team, tenant_count }))
}

pub async fn edit(user: Authenticated<User>, team: Team) -> laravel::Result<View> {
    user.authorize(TeamPolicy::update, &team).await?;

    Ok(view("teams.edit", data! { team }))
}

pub async fn update(
    user: Authenticated<User>,
    team: Team,
    Valid(input): Valid<TeamChanges>,
) -> laravel::Result<Redirect> {
    user.authorize(TeamPolicy::update, &team).await?;
    let team = tenancy::rename_team(&user, team, input.name, input.slug).await?;
    let team = tenancy::update_address(&user, team, input.address.unwrap_or_default()).await?;

    Ok(redirect!(show, &team).with("status", "Team updated."))
}

pub async fn destroy(user: Authenticated<User>, team: Team) -> laravel::Result<Redirect> {
    user.authorize(TeamPolicy::close, &team).await?;
    let team = tenancy::close_team(&user, team).await?;

    Ok(redirect!(show, &team).with("status", "Team closed."))
}
