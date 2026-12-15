use laravel::foundation::ApplicationBuilder;
use laravel::{Application, model};
use spatie_honeypot::service_provider as honeypot_provider;
use spatie_permission::{PermissionConfig, Registrar, TeamRole};

use crate::config::server::Server;
use crate::http::middleware::example_middleware;
use crate::http::middleware::resolve_team::resolve_team;
use crate::models::User;
use crate::routes;
use crate::social::X;

laravel::db::migrations!(fn migrations = "database/migrations");

pub fn configure() -> ApplicationBuilder {
    Application::configure()
        .with_migrations(migrations())
        .with_schema(laravel::db::schema!("database/schema"))
        .with_providers(|providers| {
            providers.add(spatie_permission::service_provider::<User, TeamRole>());
            providers.add(honeypot_provider());
        })
        .with_views(|views, config| {
            let honeypot = spatie_honeypot::Honeypot::new(
                laravel::crypt::Encrypter::from_config(&config.app).expect("APP_KEY is required for the public form"),
            )
            .configure(config.section::<spatie_honeypot::Config>().clone())
            .expect("honeypot configuration is invalid");
            views.minijinja(move |environment| honeypot.register(environment));
        })
        .with_config(|config, env| {
            let mut permissions = PermissionConfig::from_env(env);
            permissions.teams = true;
            config.set(permissions);
        })
        .with_services(|app| {
            app.social().extend("x", |_| X);
            // `Registrar::before` receives the subject and not the permission name.
            // `Some(true)` would allow every check, including another team's records.
            app.singleton(async |app| {
                let config = app
                    .config()
                    .get::<PermissionConfig>()
                    .cloned()
                    .ok_or_else(|| laravel::Error::msg("Permission configuration is missing."))?;
                let registrar = Registrar::<TeamRole>::new(config)?;

                Ok(registrar.before(|_subject| async { Ok(None) }))
            });
        })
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
                web.append(resolve_team);
            });
        })
}

pub fn create() -> Application {
    configure().create()
}
