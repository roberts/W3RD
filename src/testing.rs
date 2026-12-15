use laravel::Application;
use laravel::foundation::ApplicationBuilder;

/// Create a fresh application for tests, reading `.env.testing` or `.env` with the overrides below.
pub fn create() -> Application {
    configure().create()
}

pub fn configure() -> ApplicationBuilder {
    crate::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_envs([
            ("APP_ENV", "testing"),
            ("APP_DEBUG", "true"),
            ("BCRYPT_ROUNDS", "4"),
            ("BROADCAST_CONNECTION", "discard"),
            ("CACHE_STORE", "memory"),
            ("FEATURE_STORE", "memory"),
            ("MAIL_MAILER", "log"),
            ("OTEL_SDK_DISABLED", "true"),
            ("QUEUE_CONNECTION", "sync"),
            ("SEARCH_ENGINE", "database"),
            ("SESSION_DRIVER", "memory"),
            ("TRUSTED_PROXIES", ""),
            ("SMS_SENDER", "log"),
            ("WORKFLOW_STORE", "memory"),
            ("CRM_HOST", "localhost"),
            ("OPERATOR_EMAIL", "drew@drewroberts.com"),
            ("PERMISSION_GUARD", "web"),
            ("X_CLIENT_ID", "test-x-client"),
            ("X_CLIENT_SECRET", "test-x-secret"),
            ("HONEYPOT_SECONDS", "1"),
            ("HONEYPOT_MAX_SECONDS", "86400"),
            ("HONEYPOT_RANDOMIZE", "false"),
        ])
        .refresh_database()
}
