use laravel::foundation::ApplicationBuilder;
use laravel::{Application, model};

use crate::config::server::Server;
use crate::http::middleware::example_middleware;
use crate::models::User;
use crate::routes;

laravel::db::migrations!(fn migrations = "database/migrations");

pub fn configure() -> ApplicationBuilder {
    Application::configure()
        .with_migrations(migrations())
        .with_schema(laravel::db::schema!("database/schema"))
        .with_auth(|auth, _| {
            auth.session::<model::Users<User>>();
        })
        .with_routing(|routing, _| {
            routing
                .web(routes::web::routes)
                .api(routes::api::routes)
                .channels(routes::channels::routes)
                .health("/up");
        })
        .with_middleware(|middleware, config| {
            let proxies = &config.section::<Server>().trusted_proxies;

            if proxies.is_empty() {
                if config.app.env.is_production() {
                    panic!("TRUSTED_PROXIES is required when APP_ENV is production");
                }
            } else if let Err(error) = middleware.try_trust_proxies(proxies.iter().map(String::as_str)) {
                panic!("TRUSTED_PROXIES is invalid: {error}");
            }

            middleware.web(|web| {
                web.append(example_middleware);
            });
        })
}

pub fn create() -> Application {
    configure().create()
}
