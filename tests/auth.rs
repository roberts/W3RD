#[path = "support.rs"]
mod support;

use app::actions::tenancy;
use app::models::InvitationRole;
use app::models::User;
use laravel::auth::social;
use laravel::model::update;
use laravel::testing::prelude::*;

use support::{team_for, user, work_in};

#[laravel::test]
async fn x_creates_an_account_only_from_a_pending_invitation(app: Application) -> laravel::Result<()> {
    let owner = user().await?;
    let team = team_for(&owner, "North Wind", "north-wind").await?;
    work_in(team.id);
    let invitation = tenancy::invite(&owner, &team, "invited@example.com".to_owned(), InvitationRole::Member).await?;
    let social = social::fake().with("x", social::User::fake("x-100").name("Ada Lovelace"));

    app.get("/auth/x/callback").await.assert_redirect_to("/login");
    assert_eq!(User::query().count().await?, 1);

    let page = app.get(format!("/invitations/{}", invitation.id)).await;
    page.assert_ok().assert_see("North Wind");

    app.get("/auth/x/callback")
        .with_cookies_from(&page)
        .await
        .assert_redirect();

    let created = User::query()
        .filter(User::email.eq("invited@example.com"))
        .first()
        .await?
        .unwrap();
    assert_eq!(created.provider.as_deref(), Some("x"));
    assert_eq!(created.provider_id.as_deref(), Some("x-100"));
    assert!(tenancy::live_role(&created, team.id).await?.is_none());
    drop(social);

    Ok(())
}

#[laravel::test]
async fn a_declined_x_sign_in_returns_to_login(app: Application) -> laravel::Result<()> {
    let _social = social::fake().denied("x");

    app.get("/auth/x/callback").await.assert_redirect_to("/login");

    Ok(())
}

#[laravel::test]
async fn the_login_screen_offers_x_and_not_a_password(app: Application) -> laravel::Result<()> {
    app.get("/login")
        .await
        .assert_ok()
        .assert_see("Continue with X")
        .assert_dont_see_html("type=\"password\"");

    Ok(())
}

#[laravel::test]
async fn the_operator_links_once_through_x_and_a_password_is_not_a_sign_in(app: Application) -> laravel::Result<()> {
    tenancy::ensure_setup().await?;
    let mut operator = User::query()
        .filter(User::email.eq("drew@drewroberts.com"))
        .first()
        .await?
        .unwrap();
    update!(operator {
        provider: None::<String>,
        provider_id: None::<String>,
    })
    .await?;

    let social = social::fake().with(
        "x",
        social::User::fake("x-drew")
            .name("Drew Roberts")
            .verified_email("drew@drewroberts.com"),
    );
    app.get("/auth/x/callback").await.assert_redirect();
    drop(social);

    let linked = User::query()
        .filter(User::email.eq("drew@drewroberts.com"))
        .first()
        .await?
        .unwrap();
    assert_eq!(linked.provider.as_deref(), Some("x"));
    assert_eq!(linked.provider_id.as_deref(), Some("x-drew"));
    assert_eq!(User::query().count().await?, 1);

    let social = social::fake().with(
        "x",
        social::User::fake("x-drew")
            .name("A later handle")
            .verified_email("other@example.com"),
    );
    app.get("/auth/x/callback").await.assert_redirect();
    drop(social);
    let same = User::query()
        .filter(User::email.eq("drew@drewroberts.com"))
        .first()
        .await?
        .unwrap();
    assert_eq!(same.id, linked.id);
    assert_eq!(same.provider_id.as_deref(), Some("x-drew"));
    assert_eq!(User::query().count().await?, 1);

    let social = social::fake().with(
        "x",
        social::User::fake("x-other")
            .name("Drew Roberts")
            .verified_email("drew@drewroberts.com"),
    );
    app.get("/auth/x/callback").await.assert_redirect_to("/login");
    drop(social);
    assert_eq!(User::query().count().await?, 1);

    app.get("/register").await.assert_not_found();
    app.post("/login")
        .form([("email", "drew@drewroberts.com"), ("password", "secret")])
        .await
        .assert_status(405);

    Ok(())
}
