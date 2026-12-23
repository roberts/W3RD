use laravel::auth::Auth;
use laravel::model::update;
use laravel::prelude::*;

use crate::actions::tenancy;
use crate::models::{EmailVerification, User};

pub async fn show(
    auth: Auth<User>,
    session: Session,
    mut verification: EmailVerification,
) -> laravel::Result<Response> {
    if !verification.is_open() || email_held_by_someone_else(&verification).await? {
        return Ok(view("apply.email", ()).into_response());
    }

    let pending = session.get::<String>("pending_provider_id");
    let signed_in = auth.user().await?;
    let same_account = pending.as_deref() == Some(verification.provider_id.as_str())
        || signed_in.as_ref().and_then(|user| user.provider_id.as_deref()) == Some(verification.provider_id.as_str());
    if !same_account {
        if pending.is_some() || signed_in.is_some() {
            return Ok(view("apply.email", ()).into_response());
        }
        session.put("email_verification_id", verification.id);
        return Ok(Redirect::to("/auth/x/redirect").into_response());
    }

    let nickname = session.get::<String>("pending_nickname");
    let mut user = tenancy::create_user_from_provider(
        &verification.provider,
        &verification.provider_id,
        &verification.email,
        verification.name.clone(),
    )
    .await?;
    tenancy::claim_username(&mut user, nickname.as_deref()).await?;
    update!(verification {
        consumed_at: laravel::now()
    })
    .await?;
    tenancy::enroll_open_farm(&user).await?;
    auth.login(&user).await?;

    Ok(redirect!(crate::http::handlers::account::show).into_response())
}

async fn email_held_by_someone_else(verification: &EmailVerification) -> laravel::Result<bool> {
    Ok(User::query()
        .filter(User::email.eq(&verification.email))
        .first()
        .await?
        .is_some_and(|user| {
            user.provider_id
                .as_deref()
                .is_some_and(|id| id != verification.provider_id)
        }))
}
