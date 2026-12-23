use laravel::auth::{Access, policy};
use laravel::db::Builder;
use laravel::model::{BelongsTo, Faker, HasMany, IntoCreate, create, factory, model};
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::models::{JoinOffer, Team, Tenant, User};
use crate::support::tenancy::{TenantType, current_team_id, scope_is_off};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum ApplicationStatus {
    Started,
    Submitted,
    Approved,
    Declined,
    Joined,
    Shelved,
    Accepted,
}

impl ApplicationStatus {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Started => "started",
            Self::Submitted => "submitted",
            Self::Approved => "approved",
            Self::Declined => "declined",
            Self::Joined => "joined",
            Self::Shelved => "shelved",
            Self::Accepted => "accepted",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum ApplicationForm {
    Niche,
    Launch,
}

impl ApplicationForm {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Niche => "niche",
            Self::Launch => "launch",
        }
    }
}

#[model]
pub struct Application {
    pub id: i64,
    pub team_id: i64,
    pub tenant_id: i64,
    pub user_id: Option<i64>,
    pub email: String,
    pub applicant_name: String,
    pub team_name: Option<String>,
    pub team_slug: Option<String>,
    pub specialty: Option<String>,
    pub objective: Option<String>,
    pub x_username: Option<String>,
    pub github_username: Option<String>,
    pub campaign: Option<Value>,
    pub form: ApplicationForm,
    pub step_two_answers: Option<Value>,
    pub brief: Option<String>,
    pub status: ApplicationStatus,
    pub tenant_type_at_approval: Option<TenantType>,
    pub decided_by_user_id: Option<i64>,
    pub decided_at: Option<Timestamp>,
    pub joined_at: Option<Timestamp>,
    pub submitted_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
    #[belongs_to]
    pub team: BelongsTo<Team>,
    #[belongs_to]
    pub tenant: BelongsTo<Tenant>,
    #[has_many]
    pub join_offers: HasMany<JoinOffer>,
}

impl Application {
    pub fn query_for_current() -> Builder<Self> {
        if scope_is_off() {
            return Self::query();
        }

        match current_team_id() {
            Some(id) => Self::query().filter(Self::team_id.eq(id)),
            None => Self::query().filter(Self::id.eq(-1)),
        }
    }
}

pub struct ApplicationPolicy;

#[policy]
impl ApplicationPolicy {
    pub async fn view_any(user: &User) -> laravel::Result<Access> {
        let Some(team_id) = current_team_id() else {
            return Ok(Access::deny_as_not_found());
        };

        Ok(
            if crate::actions::tenancy::can_view_working_team(user, team_id).await? {
                Access::allow()
            } else {
                Access::deny_as_not_found()
            },
        )
    }

    pub async fn view(user: &User, application: &Application) -> laravel::Result<Access> {
        Ok(
            if crate::actions::tenancy::can_view_working_team(user, application.team_id).await? {
                Access::allow()
            } else {
                Access::deny_as_not_found()
            },
        )
    }

    pub async fn decide(user: &User, application: &Application) -> laravel::Result<Access> {
        if current_team_id() == Some(application.team_id) {
            let role = crate::actions::tenancy::live_role(user, application.team_id).await?;
            return Ok(match role {
                Some(crate::models::TeamRoleName::Director) => Access::allow(),
                Some(crate::models::TeamRoleName::Member | crate::models::TeamRoleName::Intern) => {
                    Access::deny("Only a director can decide an application.")
                }
                None => Access::deny_as_not_found(),
            });
        }

        Ok(Access::deny_as_not_found())
    }
}

#[factory(Application)]
pub struct ApplicationFactory;

impl ApplicationFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Application> {
        create!(Application {
            team_id: 0,
            tenant_id: 0,
            email: fake.unique().email(),
            applicant_name: fake.name(),
            specialty: Some("design".to_owned()),
            objective: Some("site".to_owned()),
            form: ApplicationForm::Niche,
            status: ApplicationStatus::Started,
        })
    }

    pub fn submitted(self) -> Self {
        self.state(|application, _| application.status(ApplicationStatus::Submitted))
    }

    pub fn approved(self) -> Self {
        self.state(|application, _| {
            application
                .status(ApplicationStatus::Approved)
                .tenant_type_at_approval(Some(TenantType::Member))
        })
    }

    pub fn declined(self) -> Self {
        self.state(|application, _| application.status(ApplicationStatus::Declined))
    }

    pub fn joined(self) -> Self {
        self.state(|application, _| application.status(ApplicationStatus::Joined))
    }

    pub fn shelved(self) -> Self {
        self.state(|application, _| application.status(ApplicationStatus::Shelved))
    }

    pub fn accepted(self) -> Self {
        self.state(|application, _| application.status(ApplicationStatus::Accepted))
    }

    pub fn launch(self) -> Self {
        self.state(|application, _| {
            application
                .form(ApplicationForm::Launch)
                .specialty(None::<String>)
                .objective(None::<String>)
        })
    }
}
