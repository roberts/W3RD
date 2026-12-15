use laravel::db::seeder;
use laravel::model::create;

use crate::actions::tenancy::ensure_setup;
use crate::models::User;

#[seeder(default, without_events)]
pub async fn database() -> laravel::Result<()> {
    ensure_setup().await?;

    if User::query()
        .filter(User::email.eq("test@example.com"))
        .exists()
        .await?
    {
        return Ok(());
    }

    create!(User::factory() {
        name: "Test User",
        email: "test@example.com",
    })
    .await?;

    Ok(())
}
