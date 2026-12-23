use laravel::prelude::*;
use laravel::view::View;

use crate::actions::tenancy;
use crate::models::Team;

#[laravel::auth::page(login)]
pub async fn show() -> laravel::Result<View> {
    let login_blurb = blurb().await?;

    Ok(view("auth.login", data! { login_blurb }))
}

async fn blurb() -> laravel::Result<String> {
    if let Some(farm_id) = laravel::context::get::<i64>("farm_team_id")
        && let Some(farm) = Team::query().find(farm_id).await?
    {
        return Ok(farm.login_blurb.unwrap_or_default());
    }
    if tenancy::on_crm()
        && let Some(primary) = tenancy::primary_team().await?
    {
        return Ok(primary.login_blurb.unwrap_or_default());
    }

    Ok(String::new())
}
