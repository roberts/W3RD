use laravel::model::update;
use laravel::prelude::*;
use laravel::view::View;

use crate::actions::tenancy;
use crate::models::{Application, ApplicationForm, Team, User};

#[laravel::input]
#[validate(authenticated)]
pub struct AccountChanges {
    #[validate(required, max_length(255))]
    name: String,
}

pub async fn show(Authenticated(user): Authenticated<User>) -> laravel::Result<View> {
    let launch = launch_for(&user).await?;
    let farm_open = launch_for_open_farm().await?;
    let account = user;

    Ok(view("account.show", data! { account, launch, farm_open }))
}

pub async fn update(
    Authenticated(mut user): Authenticated<User>,
    Valid(input): Valid<AccountChanges>,
) -> laravel::Result<Redirect> {
    update!(user { name: input.name }).await?;

    Ok(redirect!(show).with("status", "Name saved."))
}

async fn launch_for_open_farm() -> laravel::Result<bool> {
    let Some(farm_id) = laravel::context::get::<i64>("farm_team_id") else {
        return Ok(false);
    };
    let Some(farm) = Team::query().find(farm_id).await? else {
        return Ok(false);
    };

    Ok(farm.is_open())
}

async fn launch_for(user: &User) -> laravel::Result<Option<Application>> {
    let Some(farm_id) = laravel::context::get::<i64>("farm_team_id") else {
        return Ok(None);
    };
    let Some(farm) = Team::query().find(farm_id).await? else {
        return Ok(None);
    };
    if !farm.is_open() {
        return Ok(None);
    }
    let Some(tenant_id) = farm.launch_tenant_id else {
        return Ok(None);
    };
    let user_id = tenancy::model_id(user)?;

    Application::query()
        .filter(
            Application::user_id.eq(user_id)
                & Application::tenant_id.eq(tenant_id)
                & Application::form.eq(ApplicationForm::Launch),
        )
        .order_by(Application::id.desc())
        .first()
        .await
}
