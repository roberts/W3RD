#[path = "support.rs"]
mod support;

use app::actions::tenancy;
use app::models::InvitationRole;
use app::models::User;
use laravel::auth::social;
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
