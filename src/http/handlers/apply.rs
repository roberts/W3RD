use laravel::http::{Next, middleware};
use laravel::mail;
use laravel::prelude::*;
use laravel::rate_limit::{self, Limit};
use laravel::view::View;

use crate::actions::applications;
use crate::mail::email_verification::EmailVerificationMail;
use crate::models::{EmailVerification, Team, User};

/// Farm hosts answer apply routes. The CRM host refuses them before a guest is sent to login.
#[middleware]
pub async fn farm_routes(request: Request, next: Next) -> laravel::Result<Response> {
    if crate::actions::tenancy::on_crm() {
        laravel::abort!(404);
    }

    Ok(next.run(request).await)
}

#[laravel::input]
#[validate(authenticated)]
pub struct LaunchForm {
    #[validate(required, max_length(255))]
    team_name: String,
    #[transform(lowercase)]
    #[validate(required, alpha_dash, max_length(255))]
    team_slug: String,
    #[validate(required)]
    pitch: String,
}

#[laravel::input]
#[validate(anyone)]
pub struct EmailForm {
    #[validate(required, email, max_length(255))]
    email: String,
}

pub async fn create(user: Authenticated<User>) -> laravel::Result<View> {
    let farm = open_farm().await?;
    let _user = user;

    Ok(view("apply.form", data! { farm }))
}

pub async fn store(user: Authenticated<User>, Valid(input): Valid<LaunchForm>) -> laravel::Result<Redirect> {
    let farm = open_farm().await?;
    applications::store_launch(
        &user,
        &farm,
        applications::LaunchDraft {
            team_name: input.team_name,
            team_slug: input.team_slug,
            pitch: input.pitch,
        },
    )
    .await?;

    Ok(redirect!(create).with("status", "Application stored."))
}

pub async fn email_form(session: Session) -> laravel::Result<View> {
    if session.get::<String>("pending_provider_id").is_none() {
        laravel::abort!(404);
    }

    Ok(view("apply.email", ()))
}

pub async fn send_email(session: Session, Valid(input): Valid<EmailForm>) -> laravel::Result<Redirect> {
    let Some(provider_id) = session.get::<String>("pending_provider_id") else {
        laravel::abort!(404);
    };
    let email = input.email.trim().to_ascii_lowercase();
    if User::query().filter(User::email.eq(&email)).exists().await? {
        return Err(crate::actions::tenancy::invalid(
            "email",
            "That email is already on an account.",
        ));
    }
    let key = format!("apply-email:{provider_id}");
    if rate_limit::attempt(&key, Limit::per_hour(10)).await?.is_err() {
        laravel::abort!(429);
    }
    let provider = session
        .get::<String>("pending_provider")
        .unwrap_or_else(|| "x".to_owned());
    let name = session
        .get::<String>("pending_name")
        .unwrap_or_else(|| "Member".to_owned());
    let verification = laravel::model::create!(EmailVerification {
        provider: provider,
        provider_id: provider_id,
        name: name,
        email: email.clone(),
        expires_at: laravel::now().plus(24.hours()).timestamp(),
    })
    .await?;
    let verify_url = laravel::url::temporary_signed_route(
        crate::http::handlers::email_verifications::show,
        laravel::now().plus(7.days()),
        verification.id,
    )?;
    mail::to(&email).queue(EmailVerificationMail { verify_url }).await?;

    Ok(redirect!(email_form).with("status", "Check your email."))
}

async fn open_farm() -> laravel::Result<Team> {
    if crate::actions::tenancy::on_crm() {
        laravel::abort!(404);
    }
    let Some(farm_id) = laravel::context::get::<i64>("farm_team_id") else {
        laravel::abort!(404);
    };
    let farm = Team::query().find(farm_id).await?.ok_or_else(|| laravel::abort(404))?;
    if !farm.is_open() || farm.launch_tenant_id.is_none() {
        laravel::abort!(404);
    }

    Ok(farm)
}
