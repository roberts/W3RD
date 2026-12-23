use laravel::prelude::*;
use laravel::validation::InvalidInput;
use laravel::view::View;
use serde_json::Value;

use crate::actions::tenancy::{self, NewTenant};
use crate::models::{Tenant, TenantPolicy, User};
use crate::support::tenancy::TenantType;

#[laravel::input]
#[validate(authenticated)]
pub struct TenantChanges {
    #[validate(required, max_length(255))]
    name: String,
    #[transform(lowercase)]
    #[validate(required, alpha_dash, max_length(255))]
    slug: String,
    #[validate(required)]
    tenant_type: TenantType,
    #[validate(max_length(255))]
    domain: Option<String>,
    #[validate(max_length(255))]
    github_repo: Option<String>,
    step_one_choices: Option<String>,
    step_two_choices: Option<String>,
    priority: Option<i32>,
}

pub async fn index(_user: Authenticated<User>) -> laravel::Result<View> {
    let tenants = Tenant::query_for_current().order_by(Tenant::name.asc()).get().await?;

    Ok(view("tenants.index", data! { tenants }))
}

pub async fn show(user: Authenticated<User>, tenant: Tenant) -> laravel::Result<View> {
    user.authorize(TenantPolicy::view, &tenant).await?;

    Ok(view("tenants.show", data! { tenant }))
}

pub async fn edit(user: Authenticated<User>, tenant: Tenant) -> laravel::Result<View> {
    user.authorize(TenantPolicy::update, &tenant).await?;

    let step_one_document = json_document(tenant.step_one_choices.as_ref());
    let step_two_document = json_document(tenant.step_two_choices.as_ref());
    let show_priority = tenancy::can_see_priority(&user).await?;
    let edit_priority = tenancy::can_edit_priority(&user).await?;

    Ok(view(
        "tenants.edit",
        data! { tenant, step_one_document, step_two_document, show_priority, edit_priority },
    ))
}

pub async fn update(
    user: Authenticated<User>,
    tenant: Tenant,
    Valid(input): Valid<TenantChanges>,
) -> laravel::Result<Redirect> {
    user.authorize(TenantPolicy::update, &tenant).await?;
    if input.priority.is_some() && !tenancy::can_edit_priority(&user).await? {
        return Err(tenancy::invalid(
            "priority",
            "Only a director of W3RD frens can change priority.",
        ));
    }
    if let Some(priority) = input.priority
        && !(1..=100).contains(&priority)
    {
        return Err(tenancy::invalid("priority", "Enter a priority from 1 to 100."));
    }
    let input = new_tenant(tenant.team_id, input)?;
    let tenant = tenancy::update_tenant(&user, tenant, input).await?;

    Ok(redirect!(show, &tenant).with("status", "Tenant updated."))
}

pub async fn destroy(user: Authenticated<User>, tenant: Tenant) -> laravel::Result<Redirect> {
    user.authorize(TenantPolicy::close, &tenant).await?;
    tenancy::close_tenant(&user, tenant).await?;

    Ok(redirect!(index).with("status", "Tenant closed."))
}

fn new_tenant(team_id: i64, input: TenantChanges) -> laravel::Result<NewTenant> {
    Ok(NewTenant {
        team_id,
        name: input.name,
        slug: input.slug,
        tenant_type: input.tenant_type,
        domain: input.domain,
        github_repo: input.github_repo,
        step_one_choices: parse_choices("step_one_choices", input.step_one_choices)?,
        step_two_choices: parse_choices("step_two_choices", input.step_two_choices)?,
        priority: input.priority,
    })
}

fn json_document(value: Option<&Value>) -> String {
    value
        .and_then(|value| serde_json::to_string_pretty(value).ok())
        .unwrap_or_default()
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
