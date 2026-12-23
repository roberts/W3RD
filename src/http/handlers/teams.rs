use laravel::prelude::*;
use laravel::validation::Sometimes;
use laravel::view::View;

use crate::actions::tenancy::{self, TeamSettings};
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
    login_blurb: Option<String>,
    join_landing: Option<String>,
    enrollment: Option<String>,
    admin_host: Option<String>,
    launch_tenant_id: Option<String>,
    primary_tenant_id: Option<String>,
    chairman_id: Option<String>,
    cmo_id: Sometimes<Option<String>>,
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

pub async fn edit(user: Authenticated<User>) -> laravel::Result<View> {
    let team = current_settings_team().await?;
    user.authorize(TeamPolicy::update, &team).await?;
    let tenants = Tenant::query()
        .filter(Tenant::team_id.eq(team.id) & Tenant::deleted_at.is_null())
        .order_by(Tenant::name.asc())
        .get()
        .await?;
    let people = tenancy::roster(team.id).await?;
    let chairman = tenancy::model_id(&user)? == team.chairman_id;
    let child = !team.is_primary && team.source_tenant_id.is_some() && team.admin_host.is_none();
    let farm = team.admin_host.is_some();
    let on_crm = tenancy::on_crm();

    Ok(view(
        "teams.edit",
        data! { team, tenants, people, chairman, child, farm, on_crm },
    ))
}

pub async fn update(user: Authenticated<User>, Valid(input): Valid<TeamChanges>) -> laravel::Result<Redirect> {
    let team = current_settings_team().await?;
    user.authorize(TeamPolicy::update, &team).await?;
    let team = tenancy::save_settings(
        &user,
        team,
        TeamSettings {
            name: input.name,
            slug: input.slug,
            address: input.address.unwrap_or_default(),
            login_blurb: input.login_blurb,
            join_landing: input.join_landing,
            enrollment: input.enrollment,
            admin_host: input.admin_host,
            launch_tenant_id: input.launch_tenant_id,
            primary_tenant_id: input.primary_tenant_id,
            chairman_id: input.chairman_id,
            cmo_id: match input.cmo_id {
                Sometimes::Missing => None,
                Sometimes::Present(value) => Some(value.unwrap_or_default()),
            },
        },
    )
    .await?;

    Ok(redirect!(show, &team).with("status", "Team updated."))
}

async fn current_settings_team() -> laravel::Result<Team> {
    let Some(id) = crate::support::tenancy::current_team_id() else {
        laravel::abort!(404);
    };

    Team::query().find(id).await?.ok_or_else(|| laravel::abort(404))
}

pub async fn destroy(user: Authenticated<User>, team: Team) -> laravel::Result<Redirect> {
    user.authorize(TeamPolicy::close, &team).await?;
    let team = tenancy::close_team(&user, team).await?;

    Ok(redirect!(show, &team).with("status", "Team closed."))
}
