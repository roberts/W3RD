use laravel::testing::prelude::*;

#[laravel::test]
async fn the_welcome_page_renders(app: Application) {
    app.get("/")
        .await
        .assert_ok()
        .assert_see("W3RD")
        .assert_see("Smith")
        .assert_see("Grok");
}

#[laravel::test]
async fn a_missing_page_renders_the_error_view(app: Application) {
    app.get("/missing")
        .await
        .assert_not_found()
        .assert_see("404")
        .assert_see("Not Found");
}
