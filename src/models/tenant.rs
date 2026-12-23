use laravel::auth::{Access, policy};
use laravel::db::Builder;
use laravel::model::{Faker, IntoCreate, create, factory, model};
use laravel::time::Timestamp;
use serde_json::Value;

use crate::models::User;
use crate::support::tenancy::{TenantType, current_team_id, scope_is_off};

#[model]
pub struct Tenant {
    pub id: i64,
    pub team_id: i64,
    pub name: String,
    pub slug: String,
    pub tenant_type: TenantType,
    #[default]
    pub priority: i32,
    pub domain: Option<String>,
    pub github_repo: Option<String>,
    pub step_one_choices: Option<Value>,
    pub step_two_choices: Option<Value>,
    pub deleted_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

impl Tenant {
    pub fn is_open(&self) -> bool {
        self.deleted_at.is_none()
    }

    pub fn query_for_current() -> Builder<Self> {
        let query = Self::query().filter(Self::deleted_at.is_null());
        if scope_is_off() {
            return query;
        }

        match current_team_id() {
            Some(id) => query.filter(Self::team_id.eq(id)),
            None => query.filter(Self::id.eq(-1)),
        }
    }
}

pub struct TenantPolicy;

#[policy]
impl TenantPolicy {
    pub async fn view(user: &User, tenant: &Tenant) -> laravel::Result<Access> {
        Ok(
            if tenant.is_open() && crate::actions::tenancy::can_view_working_team(user, tenant.team_id).await? {
                Access::allow()
            } else {
                Access::deny_as_not_found()
            },
        )
    }

    pub async fn update(user: &User, tenant: &Tenant) -> laravel::Result<Access> {
        Ok(
            if tenant.is_open() && crate::actions::tenancy::is_working_director_of(user, tenant.team_id).await? {
                Access::allow()
            } else {
                Access::deny_as_not_found()
            },
        )
    }

    pub async fn close(user: &User, tenant: &Tenant) -> laravel::Result<Access> {
        Self::update(user, tenant).await
    }
}

#[factory(Tenant)]
pub struct TenantFactory;

impl TenantFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Tenant> {
        let name = fake.name();
        let slug = fake.unique().email().replace(['@', '.', '+'], "-").to_ascii_lowercase();

        create!(Tenant {
            team_id: 0,
            name,
            slug,
            tenant_type: TenantType::Member,
            priority: 10,
        })
    }

    pub fn founding(self) -> Self {
        self.state(|tenant, _| tenant.tenant_type(TenantType::Founding))
    }

    pub fn project(self) -> Self {
        self.state(|tenant, _| tenant.tenant_type(TenantType::Project))
    }
}
