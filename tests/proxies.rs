use laravel::http::Request;
use laravel::testing::prelude::*;

fn client_ip_app() -> Application {
    app::testing::configure()
        .with_routing(|routing, _| {
            routing.web(|route| {
                route.get("/client-ip", |request: Request| async move { request.ip().to_string() });
            });
        })
        .create()
}

fn behind_the_proxy() -> Application {
    app::testing::configure()
        .with_env("TRUSTED_PROXIES", "*")
        .with_routing(|routing, _| {
            routing.web(|route| {
                route.get("/client-ip", |request: Request| async move { request.ip().to_string() });
            });
        })
        .create()
}

#[laravel::test(app = client_ip_app)]
async fn a_forwarded_address_is_ignored_without_a_trusted_proxy(app: Application) {
    app.get("/client-ip")
        .with_ip([10, 0, 0, 1])
        .header("x-forwarded-for", "203.0.113.7")
        .await
        .assert_ok()
        .assert_see("10.0.0.1")
        .assert_dont_see("203.0.113.7");
}

#[laravel::test(app = behind_the_proxy)]
async fn a_trusted_proxy_reports_the_client(app: Application) {
    app.get("/client-ip")
        .with_ip([10, 0, 0, 1])
        .header("x-forwarded-for", "203.0.113.7")
        .await
        .assert_ok()
        .assert_see("203.0.113.7");
}
