use laravel::auth::{Access, policy};
use laravel::model::{Faker, IntoCreate, create, factory, model};
use laravel::prelude::*;
use laravel::time::Timestamp;
use laravel::time::civil::Date;
use serde::{Deserialize, Serialize};

use crate::models::User;
use crate::support::tenancy::current_team_id;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum ProjectStatus {
    Active,
    Paused,
    Delivered,
}

impl ProjectStatus {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Active => "active",
            Self::Paused => "paused",
            Self::Delivered => "delivered",
        }
    }
}

#[model]
pub struct Project {
    pub id: i64,
    pub team_id: i64,
    pub project_type: String,
    pub name: String,
    pub slug: String,
    pub status: ProjectStatus,
    pub tenant_id: Option<i64>,
    pub application_id: Option<i64>,
    pub contact_name: String,
    pub contact_email: String,
    pub github_repo: Option<String>,
    pub description: String,
    pub constitution: String,
    pub mvp_requirements: String,
    pub target_on: Option<Date>,
    pub opened_at: Timestamp,
    pub delivered_at: Option<Timestamp>,
    pub opened_by_user_id: i64,
    pub deleted_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

impl Project {
    pub fn is_open(&self) -> bool {
        self.deleted_at.is_none() && self.status != ProjectStatus::Delivered
    }
}

pub struct ProjectPolicy;

#[policy]
impl ProjectPolicy {
    pub async fn view(user: &User, project: &Project) -> laravel::Result<Access> {
        Ok(
            if project.deleted_at.is_none()
                && crate::actions::tenancy::can_view_working_team(user, project.team_id).await?
            {
                Access::allow()
            } else {
                Access::deny_as_not_found()
            },
        )
    }

    pub async fn update(user: &User, project: &Project) -> laravel::Result<Access> {
        if project.deleted_at.is_some() || current_team_id() != Some(project.team_id) {
            return Ok(Access::deny_as_not_found());
        }
        if crate::actions::tenancy::is_working_director_of(user, project.team_id).await? {
            return Ok(Access::allow());
        }
        if crate::actions::tenancy::live_role(user, project.team_id)
            .await?
            .is_some()
        {
            return Ok(Access::deny("Only a director can change a project."));
        }

        Ok(Access::deny_as_not_found())
    }
}

#[factory(Project)]
pub struct ProjectFactory;

impl ProjectFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Project> {
        let name = fake.name();
        let slug = fake.unique().email().replace(['@', '.', '+'], "-").to_ascii_lowercase();

        create!(Project {
            team_id: 0,
            project_type: "external".to_owned(),
            name,
            slug,
            status: ProjectStatus::Active,
            contact_name: fake.name(),
            contact_email: fake.unique().email(),
            description: String::new(),
            constitution: String::new(),
            mvp_requirements: String::new(),
            opened_at: laravel::now(),
            opened_by_user_id: 0,
        })
    }

    pub fn delivered(self) -> Self {
        self.state(|project, _| project.status(ProjectStatus::Delivered).delivered_at(laravel::now()))
    }

    pub fn closed(self) -> Self {
        self.state(|project, _| project.deleted_at(laravel::now()))
    }
}
