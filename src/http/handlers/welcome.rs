use laravel::prelude::*;
use laravel::view::View;

use crate::http::handlers::farm;

pub async fn show() -> laravel::Result<View> {
    if let Some(page) = farm::home().await? {
        return Ok(page);
    }

    Ok(view("welcome", ()))
}
