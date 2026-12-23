use laravel::model::{create, update};
use laravel::validation::InvalidInput;

use crate::actions::tenancy;
use crate::models::{Application, Project, ProjectStatus, User};
use crate::support::tenancy::github_repo;

pub struct ProjectInput {
    pub name: String,
    pub slug: String,
    pub contact_name: String,
    pub contact_email: String,
    pub github_repo: Option<String>,
    pub description: String,
    pub constitution: String,
    pub mvp_requirements: String,
    pub target_on: Option<laravel::time::civil::Date>,
    pub status: ProjectStatus,
    pub tenant_id: Option<i64>,
}

pub async fn open_from_application(director: &User, application: &Application) -> laravel::Result<Project> {
    let base = slugify(&application.applicant_name);
    let taken = Project::query()
        .filter(Project::team_id.eq(application.team_id) & Project::slug.eq(&base) & Project::deleted_at.is_null())
        .exists()
        .await?;
    let slug = if taken {
        format!("{base}-pending-{}", application.id)
    } else {
        base.clone()
    };
    let mut project = create!(Project {
        team_id: application.team_id,
        project_type: "external".to_owned(),
        name: application.applicant_name.clone(),
        slug,
        status: ProjectStatus::Active,
        tenant_id: Some(application.tenant_id),
        application_id: Some(application.id),
        contact_name: application.applicant_name.clone(),
        contact_email: application.email.clone(),
        description: application.brief.clone().unwrap_or_default(),
        constitution: String::new(),
        mvp_requirements: String::new(),
        opened_at: laravel::now(),
        opened_by_user_id: tenancy::model_id(director)?,
    })
    .await?;
    if taken {
        let slug = format!("{base}-{}", project.id);
        update!(project { slug: slug }).await?;
    }

    Ok(project)
}

pub async fn save(
    team_id: i64,
    project_id: Option<i64>,
    opened_by: i64,
    input: ProjectInput,
) -> laravel::Result<Project> {
    let slug = input.slug.trim().to_ascii_lowercase();
    if slug.is_empty() {
        return Err(field_error("slug", "Enter a short name."));
    }
    let repo = match input.github_repo.as_deref() {
        Some(value) if !value.trim().is_empty() => {
            github_repo(value).map_err(|message| field_error("github_repo", message))?
        }
        _ => None,
    };
    let mut taken_query =
        Project::query().filter(Project::team_id.eq(team_id) & Project::slug.eq(&slug) & Project::deleted_at.is_null());
    if let Some(id) = project_id {
        taken_query = taken_query.filter(Project::id.ne(id));
    }
    let taken = taken_query.exists().await?;
    if taken {
        return Err(field_error("slug", "That short name is already in use."));
    }

    let delivered_at = match input.status {
        ProjectStatus::Delivered => Some(laravel::now()),
        _ => None,
    };

    if let Some(id) = project_id {
        let mut project = Project::query().find(id).await?.ok_or_else(|| laravel::abort(404))?;
        if project.status == ProjectStatus::Delivered && input.status == ProjectStatus::Delivered {
            update!(project {
                name: input.name,
                slug: slug,
                contact_name: input.contact_name,
                contact_email: input.contact_email,
                github_repo: repo,
                description: input.description,
                constitution: input.constitution,
                mvp_requirements: input.mvp_requirements,
                target_on: input.target_on,
                status: input.status,
                tenant_id: input.tenant_id,
            })
            .await?;
        } else {
            update!(project {
                name: input.name,
                slug: slug,
                contact_name: input.contact_name,
                contact_email: input.contact_email,
                github_repo: repo,
                description: input.description,
                constitution: input.constitution,
                mvp_requirements: input.mvp_requirements,
                target_on: input.target_on,
                status: input.status,
                tenant_id: input.tenant_id,
                delivered_at: delivered_at,
            })
            .await?;
        }
        return Ok(project);
    }

    create!(Project {
        team_id,
        project_type: "external".to_owned(),
        name: input.name,
        slug,
        status: input.status,
        tenant_id: input.tenant_id,
        contact_name: input.contact_name,
        contact_email: input.contact_email,
        github_repo: repo,
        description: input.description,
        constitution: input.constitution,
        mvp_requirements: input.mvp_requirements,
        target_on: input.target_on,
        opened_at: laravel::now(),
        opened_by_user_id: opened_by,
        delivered_at,
    })
    .await
}

fn slugify(value: &str) -> String {
    let slug = value.trim().to_ascii_lowercase();
    if slug.is_empty() { "project".to_owned() } else { slug }
}

fn field_error(field: &str, message: &str) -> laravel::Error {
    let mut errors = InvalidInput::new();
    errors.add(field, message);
    errors.into()
}
