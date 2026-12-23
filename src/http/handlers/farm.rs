use laravel::prelude::*;
use laravel::view::View;

use crate::models::Team;

pub async fn home() -> laravel::Result<Option<View>> {
    let Some(farm_id) = laravel::context::get::<i64>("farm_team_id") else {
        return Ok(None);
    };
    let Some(farm) = Team::query().find(farm_id).await? else {
        return Ok(None);
    };

    Ok(Some(view("farms.home", data! { farm })))
}
