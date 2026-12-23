use laravel::auth::{Access, policy};
use laravel::model::{IntoCreate, create, factory, model};
use laravel::time::Timestamp;
use laravel::time::civil::Date;

use crate::models::User;
use crate::support::tenancy::current_team_id;

#[model]
pub struct ApplicationSummary {
    pub id: i64,
    pub team_id: i64,
    pub sent_on: Date,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

pub struct ApplicationSummaryPolicy;

#[policy]
impl ApplicationSummaryPolicy {
    pub async fn view(user: &User, summary: &ApplicationSummary) -> laravel::Result<Access> {
        Ok(
            if current_team_id() == Some(summary.team_id)
                && crate::actions::tenancy::is_working_director_of(user, summary.team_id).await?
            {
                Access::allow()
            } else {
                Access::deny_as_not_found()
            },
        )
    }
}

#[factory(ApplicationSummary)]
pub struct ApplicationSummaryFactory;

impl ApplicationSummaryFactory {
    fn definition(_fake: &mut laravel::model::Faker) -> impl IntoCreate<ApplicationSummary> {
        create!(ApplicationSummary {
            team_id: 0,
            sent_on: laravel::now().date(),
        })
    }
}
