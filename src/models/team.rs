use laravel::auth::{Access, policy};
use laravel::db::Builder;
use laravel::model::{Faker, IntoCreate, create, factory, model};
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::models::{Tenant, User};
use crate::support::tenancy::{current_team_id, scope_is_off};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum TeamType {
    Ordinary,
    Founded,
}

impl TeamType {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Ordinary => "ordinary",
            Self::Founded => "founded",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum TeamRoleName {
    Director,
    Member,
    Intern,
}

impl TeamRoleName {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Director => "director",
            Self::Member => "member",
            Self::Intern => "intern",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "director" => Some(Self::Director),
            "member" => Some(Self::Member),
            "intern" => Some(Self::Intern),
            _ => None,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum Enrollment {
    InviteOnly,
    Open,
}

impl Enrollment {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::InviteOnly => "invite_only",
            Self::Open => "open",
        }
    }
}

#[model(route_key = "slug")]
pub struct Team {
    pub id: i64,
    pub name: String,
    pub slug: String,
    pub address: Option<String>,
    pub team_type: TeamType,
    #[default]
    pub enrollment: Enrollment,
    pub is_primary: bool,
    pub admin_host: Option<String>,
    pub login_blurb: Option<String>,
    pub join_landing: Option<String>,
    pub suspended_at: Option<Timestamp>,
    pub deleted_at: Option<Timestamp>,
    pub chairman_id: i64,
    pub cmo_id: Option<i64>,
    pub source_tenant_id: Option<i64>,
    pub launch_tenant_id: Option<i64>,
    pub primary_tenant_id: Option<i64>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

impl Team {
    pub fn is_open(&self) -> bool {
        self.deleted_at.is_none() && self.suspended_at.is_none()
    }

    pub fn is_closed(&self) -> bool {
        self.deleted_at.is_some()
    }

    pub fn query_for_current() -> Builder<Self> {
        let query = Self::query().filter(Self::deleted_at.is_null() & Self::suspended_at.is_null());
        if scope_is_off() {
            return query;
        }

        match current_team_id() {
            Some(id) => query.filter(Self::id.eq(id)),
            None => query.filter(Self::id.eq(-1)),
        }
    }

    /// A founded team sources to the team that owns `source_tenant_id`.
    /// Any other team except the primary team sources to the primary team.
    pub async fn source_team(&self) -> laravel::Result<Option<Self>> {
        if self.is_primary {
            return Ok(None);
        }

        if let Some(tenant_id) = self.source_tenant_id
            && let Some(tenant) = Tenant::query().find(tenant_id).await?
        {
            return Self::query().find(tenant.team_id).await;
        }

        Self::query().filter(Self::is_primary.eq(true)).first().await
    }
}

pub struct TeamPolicy;

#[policy]
impl TeamPolicy {
    pub async fn view(user: &User, team: &Team) -> laravel::Result<Access> {
        Ok(if crate::actions::tenancy::can_view_team(user, team).await? {
            Access::allow()
        } else {
            Access::deny_as_not_found()
        })
    }

    pub async fn update(user: &User, team: &Team) -> laravel::Result<Access> {
        Ok(
            if team.is_open() && crate::actions::tenancy::is_working_director(user, team).await? {
                Access::allow()
            } else {
                Access::deny_as_not_found()
            },
        )
    }

    pub async fn close(user: &User, team: &Team) -> laravel::Result<Access> {
        if team.is_primary {
            return Ok(Access::deny("The primary team stays open."));
        }

        Ok(
            if team.deleted_at.is_none() && crate::actions::tenancy::is_working_director(user, team).await? {
                Access::allow()
            } else {
                Access::deny_as_not_found()
            },
        )
    }
}

#[factory(Team)]
pub struct TeamFactory;

impl TeamFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Team> {
        let name = fake.name();
        let slug = fake.unique().email().replace(['@', '.', '+'], "-").to_ascii_lowercase();

        create!(Team {
            name,
            slug,
            team_type: TeamType::Ordinary,
            is_primary: false,
            chairman_id: 0,
        })
    }

    pub fn primary(self) -> Self {
        self.state(|team, _| team.is_primary(true))
    }

    pub fn founded(self) -> Self {
        self.state(|team, _| team.team_type(TeamType::Founded))
    }
}
