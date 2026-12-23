use laravel::auth::{Access, policy};
use laravel::db::Builder;
use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

use crate::models::{Project, User};
use crate::support::tenancy::{current_team_id, scope_is_off};

#[model]
pub struct TeamRecord {
    pub id: i64,
    pub team_id: i64,
    pub tenant_id: Option<i64>,
    pub project_id: Option<i64>,
    pub title: String,
    pub body: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
    #[belongs_to]
    pub project: BelongsTo<Option<Project>>,
}

impl TeamRecord {
    pub fn query_for_current() -> Builder<Self> {
        let query = Self::query();
        if scope_is_off() {
            return query;
        }

        match current_team_id() {
            Some(id) => query.filter(Self::team_id.eq(id)),
            None => query.filter(Self::id.eq(-1)),
        }
    }
}

pub struct TeamRecordPolicy;

#[policy]
impl TeamRecordPolicy {
    pub async fn view(user: &User, record: &TeamRecord) -> laravel::Result<Access> {
        Ok(
            if crate::actions::tenancy::can_view_working_team(user, record.team_id).await? {
                Access::allow()
            } else {
                Access::deny_as_not_found()
            },
        )
    }

    pub async fn create(user: &User) -> laravel::Result<Access> {
        let Some(team_id) = current_team_id() else {
            return Ok(Access::deny_as_not_found());
        };

        Ok(if crate::actions::tenancy::can_write_records(user, team_id).await? {
            Access::allow()
        } else {
            Access::deny("An intern can view working records.")
        })
    }

    pub async fn update(user: &User, record: &TeamRecord) -> laravel::Result<Access> {
        Ok(
            if crate::actions::tenancy::can_write_records(user, record.team_id).await?
                && current_team_id() == Some(record.team_id)
            {
                Access::allow()
            } else {
                Access::deny_as_not_found()
            },
        )
    }
}

#[factory(TeamRecord)]
pub struct TeamRecordFactory;

impl TeamRecordFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<TeamRecord> {
        create!(TeamRecord {
            team_id: 0,
            title: fake.sentence(),
            body: fake.paragraph(),
        })
    }
}
