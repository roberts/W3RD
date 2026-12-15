use laravel::auth::Auth;
use laravel::http::{Next, middleware};
use laravel::prelude::*;

use crate::actions::tenancy::operator_on_crm;
use crate::models::User;

#[middleware]
pub async fn authorize_operator(auth: Auth<User>, request: Request, next: Next) -> laravel::Result<Response> {
    let Some(user) = auth.user().await? else {
        laravel::abort!(404);
    };

    if !operator_on_crm(&user) {
        laravel::abort!(404);
    }

    Ok(next.run(request).await)
}
