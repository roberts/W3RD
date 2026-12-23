use laravel::prelude::*;

use laravel::validation::ValidRequest;

use crate::actions::applications;
use crate::http::handlers::applications as pages;
use crate::models::{Application, ApplicationPolicy, ApplicationStatus, User};

#[laravel::input]
#[validate(authenticated)]
pub struct Decision {
    team_slug: Option<String>,
}

pub async fn store(
    user: Authenticated<User>,
    application: Application,
    input: ValidRequest<Decision>,
) -> laravel::Result<Response> {
    let (input, request) = input.into_parts();
    user.authorize(ApplicationPolicy::decide, &application).await?;
    if matches!(
        application.status,
        ApplicationStatus::Submitted | ApplicationStatus::Shelved
    ) {
        applications::approve(&user, application.id, input.team_slug).await?;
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
