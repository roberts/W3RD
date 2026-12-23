#![allow(dead_code)]

use app::actions::tenancy::{self, Memory};
use app::models::{Team, User};
use serde_json::json;

pub async fn user() -> laravel::Result<User> {
    User::factory().create().await
}

pub async fn team_for(owner: &User, name: &str, slug: &str) -> laravel::Result<Team> {
    tenancy::ensure_catalog().await?;
    tenancy::create_team(owner, name.to_owned(), slug.to_owned(), &Memory::new(None)).await
}

pub fn work_in(team_id: i64) {
    laravel::context::add("team_id", team_id);
    laravel::context::add("team_scope", "enforce");
    laravel::context::add("on_crm", true);
}

pub fn session(team_id: i64) -> serde_json::Value {
    json!({ "current_team_id": team_id })
}

pub fn from_matches(email: &laravel::mail::Email) -> bool {
    let config = laravel::config();
    let from = &config.section::<laravel::config::mail::Mail>().from;
    email.from().email() == from.email() && email.from().name() == from.name()
}
