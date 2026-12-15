use laravel::prelude::*;

use crate::actions::applications;
use crate::http::handlers::applications as pages;
use crate::models::{Application, ApplicationPolicy, ApplicationStatus, User};

pub async fn store(user: Authenticated<User>, application: Application, request: Request) -> laravel::Result<Response> {
    user.authorize(ApplicationPolicy::decide, &application).await?;
    if application.status == ApplicationStatus::Submitted {
        applications::approve(&user, application.id).await?;
    }

    decided(&user, application.id, &request).await
}

pub(crate) async fn decided(_user: &Authenticated<User>, id: i64, request: &Request) -> laravel::Result<Response> {
    let application = Application::query()
        .with(Application::tenant)
        .find(id)
        .await?
        .ok_or_else(|| laravel::abort(404))?;

    if request.header("hx-request").is_some() {
        let can_decide = true;
        let application = pages::with_decider(&application).await?;
        return Ok(view("applications.row", data! { application, can_decide }).into_response());
    }

    Ok(redirect!(pages::show, &application).into_response())
}
