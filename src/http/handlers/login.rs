use laravel::prelude::*;
use laravel::view::View;

#[laravel::auth::page(login)]
pub async fn show() -> View {
    view("auth.login", ())
}
