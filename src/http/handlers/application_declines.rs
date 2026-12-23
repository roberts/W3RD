use laravel::prelude::*;

use crate::actions::applications;
use crate::http::handlers::application_approvals;
use crate::models::{Application, ApplicationPolicy, ApplicationStatus, User};

pub async fn store(user: Authenticated<User>, application: Application, request: Request) -> laravel::Result<Response> {
    user.authorize(ApplicationPolicy::decide, &application).await?;
    if matches!(
        application.status,
        ApplicationStatus::Submitted | ApplicationStatus::Shelved
    ) {
        applications::decline(&user, application.id).await?;
    }

    application_approvals::decided(&user, application.id, &request).await
}
