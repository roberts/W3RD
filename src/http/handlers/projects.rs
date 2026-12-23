use laravel::model::update;
use laravel::prelude::*;
use laravel::time::civil::Date;
use laravel::view::View;

use crate::actions::projects::{self, ProjectInput};
use crate::actions::tenancy;
use crate::models::{Project, ProjectPolicy, ProjectStatus, TeamRoleName, Tenant, User};
use crate::support::tenancy::current_team_id;

#[laravel::input]
#[validate(authenticated)]
pub struct ProjectForm {
    #[validate(required, max_length(255))]
    name: String,
    #[transform(lowercase)]
    #[validate(required, max_length(255))]
    slug: String,
    #[validate(required, max_length(255))]
    contact_name: String,
    #[validate(required, email, max_length(255))]
    contact_email: String,
    #[validate(max_length(255))]
    github_repo: Option<String>,
    description: Option<String>,
    constitution: Option<String>,
    mvp_requirements: Option<String>,
    target_on: Option<Date>,
    status: Option<String>,
    tenant_id: Option<i64>,
}

pub async fn index(user: Authenticated<User>) -> laravel::Result<View> {
    let Some(team_id) = current_team_id() else {
        laravel::abort!(404);
    };
    if tenancy::live_role(&user, team_id).await?.is_none() {
        laravel::abort!(404);
    }
    let projects = Project::query()
        .filter(Project::team_id.eq(team_id) & Project::deleted_at.is_null())
        .order_by(Project::id.asc())
        .get()
        .await?;

    Ok(view("projects.index", data! { projects }))
}

pub async fn create(user: Authenticated<User>) -> laravel::Result<View> {
    require_director(&user).await?;
    let tenants = current_tenants().await?;

    let project: Option<Project> = None;

    Ok(view("projects.form", data! { tenants, project }))
}

pub async fn store(user: Authenticated<User>, Valid(input): Valid<ProjectForm>) -> laravel::Result<Redirect> {
    let team_id = require_director(&user).await?;
    let tenant_id = owned_tenant(team_id, input.tenant_id).await?;
    let project = projects::save(team_id, None, tenancy::model_id(&user)?, form_input(input, tenant_id)?).await?;

    Ok(redirect!(show, &project).with("status", "Project opened."))
}

pub async fn show(user: Authenticated<User>, project: Project, session: Session) -> laravel::Result<Response> {
    if tenancy::follow_item(&user, &session, &format!("project:{}", project.id), project.team_id).await? {
        return Ok(redirect!(show, &project).into_response());
    }
    user.authorize(ProjectPolicy::view, &project).await?;
    let tenant = match project.tenant_id {
        Some(id) => Tenant::query().find(id).await?,
        None => None,
    };

    Ok(view("projects.show", data! { project, tenant }).into_response())
}

pub async fn edit(user: Authenticated<User>, project: Project) -> laravel::Result<View> {
    user.authorize(ProjectPolicy::update, &project).await?;
    let tenants = current_tenants().await?;

    Ok(view("projects.form", data! { project, tenants }))
}

pub async fn update(
    user: Authenticated<User>,
    project: Project,
    Valid(input): Valid<ProjectForm>,
) -> laravel::Result<Redirect> {
    user.authorize(ProjectPolicy::update, &project).await?;
    let tenant_id = owned_tenant(project.team_id, input.tenant_id).await?;
    let project = projects::save(
        project.team_id,
        Some(project.id),
        project.opened_by_user_id,
        form_input(input, tenant_id)?,
    )
    .await?;

    Ok(redirect!(show, &project).with("status", "Project updated."))
}

pub async fn destroy(user: Authenticated<User>, mut project: Project) -> laravel::Result<Redirect> {
    user.authorize(ProjectPolicy::update, &project).await?;
    update!(project {
        deleted_at: laravel::now()
    })
    .await?;

    Ok(redirect!(index).with("status", "Project closed."))
}

fn form_input(input: ProjectForm, tenant_id: Option<i64>) -> laravel::Result<ProjectInput> {
    let status = match input.status.as_deref().unwrap_or("active") {
        "paused" => ProjectStatus::Paused,
        "delivered" => ProjectStatus::Delivered,
        _ => ProjectStatus::Active,
    };

    Ok(ProjectInput {
        name: input.name,
        slug: input.slug,
        contact_name: input.contact_name,
        contact_email: input.contact_email,
        github_repo: input.github_repo,
        description: input.description.unwrap_or_default(),
        constitution: input.constitution.unwrap_or_default(),
        mvp_requirements: input.mvp_requirements.unwrap_or_default(),
        target_on: input.target_on,
        status,
        tenant_id,
    })
}

async fn require_director(user: &User) -> laravel::Result<i64> {
    let Some(team_id) = current_team_id() else {
        laravel::abort!(404);
    };
    if tenancy::live_role(user, team_id).await? != Some(TeamRoleName::Director) {
        laravel::abort!(403);
    }

    Ok(team_id)
}

async fn owned_tenant(team_id: i64, tenant_id: Option<i64>) -> laravel::Result<Option<i64>> {
    let Some(tenant_id) = tenant_id else {
        return Ok(None);
    };
    let belongs = Tenant::query()
        .filter(Tenant::id.eq(tenant_id) & Tenant::team_id.eq(team_id) & Tenant::deleted_at.is_null())
        .exists()
        .await?;
    if !belongs {
        laravel::abort!(404);
    }

    Ok(Some(tenant_id))
}

async fn current_tenants() -> laravel::Result<Vec<Tenant>> {
    let Some(team_id) = current_team_id() else {
        return Ok(Vec::new());
    };

    Tenant::query()
        .filter(Tenant::team_id.eq(team_id) & Tenant::deleted_at.is_null())
        .order_by(Tenant::name.asc())
        .get()
        .await
}
