use laravel::http::{Next, middleware};
use laravel::prelude::*;

use crate::actions::applications;

/// The niche site's origin must be `https://` plus the bare domain in the path.
/// A `www` path, a missing origin, or a different origin stops here.
#[middleware]
pub async fn form_origin(request: Request, next: Next) -> laravel::Result<Response> {
    let domain = request.route("domain").unwrap_or("").to_owned();
    let origin = request.header("origin").map(str::to_owned);

    if domain.to_ascii_lowercase().starts_with("www.") || !origin_matches(origin.as_deref(), &domain) {
        return Ok(unavailable());
    }

    let allowed = origin.unwrap_or_default();
    if request.method().as_str() == "OPTIONS" {
        return Ok(Response::new("")
            .with_status(204)
            .with_header("access-control-allow-origin", allowed)
            .with_header("access-control-allow-methods", "GET, POST, OPTIONS")
            .with_header(
                "access-control-allow-headers",
                "content-type, hx-request, hx-target, hx-current-url, hx-trigger",
            ));
    }

    let response = next.run(request).await;
    Ok(response.with_header("access-control-allow-origin", allowed))
}

fn origin_matches(origin: Option<&str>, domain: &str) -> bool {
    let Some(origin) = origin else {
        return false;
    };
    let Some(host) = origin.strip_prefix("https://") else {
        return false;
    };
    !host.is_empty() && !host.contains(['/', ':', ' ']) && host.eq_ignore_ascii_case(domain)
}

fn unavailable() -> Response {
    Response::new(applications::UNAVAILABLE).with_header("content-type", "text/html; charset=utf-8")
}
