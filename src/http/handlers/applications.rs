use std::collections::HashMap;

use laravel::prelude::*;
use laravel::view::View;
use serde_json::{Value, json};

use crate::models::{Application, ApplicationPolicy, User};

pub async fn index(user: Authenticated<User>) -> laravel::Result<View> {
    user.authorize(ApplicationPolicy::view_any, ()).await?;
    let rows = Application::query_for_current()
        .with(Application::tenant)
        .order_by(Application::id.asc())
        .get()
        .await?;
    let applications = with_deciders(&rows).await?;
    let can_decide = crate::actions::tenancy::live_role(&user, working_team_id()).await?
        == Some(crate::models::TeamRoleName::Director);

    Ok(view("applications.index", data! { applications, can_decide }))
}

pub async fn show(user: Authenticated<User>, application: Application, session: Session) -> laravel::Result<Response> {
    if crate::actions::tenancy::follow_item(
        &user,
        &session,
        &format!("application:{}", application.id),
        application.team_id,
    )
    .await?
    {
        return Ok(redirect!(show, &application).into_response());
    }
    user.authorize(ApplicationPolicy::view, &application).await?;
    let application = Application::query()
        .with(Application::tenant)
        .find(application.id)
        .await?
        .ok_or_else(|| laravel::abort(404))?;
    let can_decide = crate::actions::tenancy::is_working_director_of(&user, application.team_id).await?;
    let application = with_decider(&application).await?;

    Ok(view("applications.show", data! { application, can_decide }).into_response())
}

/// The decider is a user, whose key is `u64`, while the column is `i64`. The page carries the name beside the row.
pub(crate) async fn with_decider(application: &Application) -> laravel::Result<Value> {
    let names = decider_names(std::slice::from_ref(application)).await?;
    Ok(attach(
        application,
        application.decided_by_user_id.and_then(|id| names.get(&id)),
    ))
}

async fn with_deciders(applications: &[Application]) -> laravel::Result<Vec<Value>> {
    let names = decider_names(applications).await?;
    Ok(applications
        .iter()
        .map(|application| {
            attach(
                application,
                application.decided_by_user_id.and_then(|id| names.get(&id)),
            )
        })
        .collect())
}

async fn decider_names(applications: &[Application]) -> laravel::Result<HashMap<i64, String>> {
    let ids: Vec<u64> = applications
        .iter()
        .filter_map(|application| application.decided_by_user_id)
        .filter_map(|id| u64::try_from(id).ok())
        .collect();
    if ids.is_empty() {
        return Ok(HashMap::new());
    }

    let users = User::query().filter(User::id.is_in(ids)).get().await?;
    Ok(users
        .into_iter()
        .filter_map(|user| i64::try_from(user.id).ok().map(|id| (id, user.name)))
        .collect())
}

fn attach(application: &Application, name: Option<&String>) -> Value {
    let mut value = serde_json::to_value(application).unwrap_or_else(|_| json!({}));
    if let (Some(object), Some(name)) = (value.as_object_mut(), name) {
        object.insert("decided_by".to_owned(), json!({ "name": name }));
    }
    value
}

fn working_team_id() -> i64 {
    laravel::context::get("team_id").unwrap_or(0)
}
