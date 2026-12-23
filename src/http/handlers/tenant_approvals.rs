use laravel::prelude::*;
use laravel::validation::InvalidInput;
use laravel::view::View;
use serde_json::Value;

use crate::actions::tenancy::{self, NewTenant};
use crate::models::{Team, User};
use crate::support::tenancy::TenantType;

#[laravel::input]
#[validate(authenticated)]
pub struct Approval {
    #[validate(required)]
    team_id: i64,
    #[validate(required, max_length(255))]
    name: String,
    #[transform(lowercase)]
    #[validate(required, alpha_dash, max_length(255))]
    slug: String,
    #[validate(required)]
    tenant_type: TenantType,
    #[validate(max_length(255))]
    domain: Option<String>,
    step_one_choices: Option<String>,
    step_two_choices: Option<String>,
}

pub async fn create(user: Authenticated<User>) -> laravel::Result<View> {
    if !tenancy::is_admin_director(&user).await? {
        laravel::abort!(403);
    }

    let teams = Team::query()
        .filter(Team::deleted_at.is_null())
        .order_by(Team::name.asc())
        .get()
        .await?;

    Ok(view("teams.admin.approve", data! { teams }))
}

pub async fn store(user: Authenticated<User>, Valid(input): Valid<Approval>) -> laravel::Result<Redirect> {
    if !tenancy::is_admin_director(&user).await? {
        laravel::abort!(403);
    }

    let tenant = tenancy::approve_tenant(
        &user,
        NewTenant {
            team_id: input.team_id,
            name: input.name,
            slug: input.slug,
            tenant_type: input.tenant_type,
            domain: input.domain,
            github_repo: None,
            step_one_choices: parse_choices("step_one_choices", input.step_one_choices)?,
            step_two_choices: parse_choices("step_two_choices", input.step_two_choices)?,
            priority: None,
        },
    )
    .await?;

    Ok(redirect!(create).with("status", format!("{} added.", tenant.name)))
}

fn parse_choices(field: &str, value: Option<String>) -> laravel::Result<Option<Value>> {
    let Some(value) = value else {
        return Ok(None);
    };
    let value = value.trim();
    if value.is_empty() {
        return Ok(None);
    }

    serde_json::from_str(value).map(Some).map_err(|_| {
        let mut errors = InvalidInput::new();
        errors.add(field, "Enter JSON for the choices.");
        laravel::Error::from(errors)
    })
}
