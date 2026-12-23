use laravel::prelude::*;

use crate::actions::applications;
use crate::models::{Application, ApplicationPolicy, User};

pub async fn store(user: Authenticated<User>, application: Application) -> laravel::Result<Redirect> {
    user.authorize(ApplicationPolicy::decide, &application).await?;
    applications::shelve(&user, application.id).await?;

    Ok(redirect!(crate::http::handlers::applications::show, &application).with("status", "Application shelved."))
}
