use laravel::http::{Middleware, Next, Request, Response, middleware};
use spatie_honeypot::{Honeypot, ProtectAgainstSpam, Spam, SpamResponder};

use crate::actions::applications;

/// Every failed honeypot check on the public form is the same generic fragment.
pub struct FormUnavailable;

impl SpamResponder for FormUnavailable {
    async fn respond(&self, _request: Request, _next: Next, _reason: Spam) -> laravel::Result<Response> {
        Ok(Response::new(applications::UNAVAILABLE).with_header("content-type", "text/html; charset=utf-8"))
    }
}

/// Uses the honeypot singleton so the template token and this check share one encrypter.
#[middleware]
pub async fn protect_public_form(request: Request, next: Next) -> laravel::Result<Response> {
    let honeypot = laravel::resolve::<Honeypot>().await?;
    let guard = ProtectAgainstSpam::new((*honeypot).clone()).respond_with(FormUnavailable);
    Middleware::handle(&guard, request, next).await
}
