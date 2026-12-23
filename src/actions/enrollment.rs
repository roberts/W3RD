use crate::actions::tenancy;
use crate::models::{Team, User};

/// Adds the intern role on an open farm when the person has no role there.
pub async fn enroll(user: &User) -> laravel::Result<()> {
    let Some(farm_id) = laravel::context::get::<i64>("farm_team_id") else {
        return Ok(());
    };
    let Some(farm) = Team::query().find(farm_id).await? else {
        return Ok(());
    };
    if !farm.is_open() || farm.enrollment != crate::models::Enrollment::Open {
        return Ok(());
    }
    if tenancy::live_role(user, farm.id).await?.is_some() {
        return Ok(());
    }

    tenancy::assign_intern(user, farm.id).await
}
