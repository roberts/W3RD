pub mod authorize_operator;
pub mod form_origin;
pub mod form_spam;
pub mod redirect_intern;
pub mod resolve_team;

use laravel::http::{Next, middleware};
use laravel::prelude::*;

#[middleware]
pub async fn example_middleware(request: Request, next: Next) -> Response {
    next.run(request).await
}
