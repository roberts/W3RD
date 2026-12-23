#[path = "support.rs"]
mod support;

use app::actions::tenancy::{self, Memory};
use app::models::{
    Application, ApplicationForm, ApplicationStatus, Enrollment, InvitationRole, JoinOffer, Tenant, User,
};
use app::support::tenancy::TenantType;
use laravel::auth::social;
use laravel::mail;
use laravel::model::{create, update};
use laravel::testing::prelude::*;
use laravel::time::ToSpan;
use serde_json::json;

use support::{team_for, user, work_in};

#[laravel::test]
async fn x_creates_an_account_only_from_a_pending_invitation(app: laravel::Application) -> laravel::Result<()> {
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
async fn a_declined_x_sign_in_returns_to_login(app: laravel::Application) -> laravel::Result<()> {
    let _social = social::fake().denied("x");

    app.get("/auth/x/callback").await.assert_redirect_to("/login");

    Ok(())
}

#[laravel::test]
async fn the_login_screen_offers_x_and_not_a_password(app: laravel::Application) -> laravel::Result<()> {
    app.get("/login")
        .await
        .assert_ok()
        .assert_see("Continue with X")
        .assert_dont_see_html("type=\"password\"");

    Ok(())
}

#[laravel::test]
async fn the_operator_links_once_through_x_and_a_password_is_not_a_sign_in(
    app: laravel::Application,
) -> laravel::Result<()> {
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

fn profile(id: &str, name: &str, email: Option<&str>, nickname: Option<&str>) -> social::User {
    let mut built = social::User::fake(id).name(name);
    if let Some(email) = email {
        built = built.verified_email(email);
    }
    let mut profile: social::User = built.into();
    profile.nickname = nickname.map(str::to_owned);
    profile
}

#[laravel::test]
async fn login_pages_show_the_primary_blurb_or_the_farm_blurb(app: laravel::Application) -> laravel::Result<()> {
    tenancy::ensure_setup().await?;
    let mut primary = tenancy::primary_team().await?.unwrap();
    update!(primary {
        login_blurb: Some("Frens welcome.".to_owned())
    })
    .await?;

    app.get("/login").await.assert_ok().assert_see("Frens welcome.");

    let owner = user().await?;
    let mut farm = team_for(&owner, "North Farm", "north-farm").await?;
    update!(farm {
        admin_host: Some("north.example".to_owned()),
        login_blurb: Some("Bring the work.".to_owned()),
    })
    .await?;

    app.get("/")
        .header("host", "north.example")
        .await
        .assert_ok()
        .assert_see("North Farm")
        .assert_see("Bring the work.")
        .assert_dont_see("Frens welcome.");
    app.get("/login")
        .header("host", "north.example")
        .await
        .assert_ok()
        .assert_see("Bring the work.")
        .assert_see("Continue with X")
        .assert_dont_see("Frens welcome.");

    Ok(())
}

#[laravel::test]
async fn the_role_redirect_runs_once_when_x_sign_in_finishes(app: laravel::Application) -> laravel::Result<()> {
    let owner = user().await?;
    let mut farm = team_for(&owner, "North Farm", "north-farm").await?;
    update!(farm {
        admin_host: Some("north.example".to_owned()),
        enrollment: Enrollment::Open,
        login_blurb: Some("Bring the work.".to_owned()),
    })
    .await?;
    let mut intern = user().await?;
    work_in(farm.id);
    let invitation = tenancy::invite(&owner, &farm, intern.email.clone(), InvitationRole::Intern).await?;
    tenancy::accept_invitation(&intern, invitation.id, &Memory::new(None)).await?;
    update!(intern {
        provider: Some("x".to_owned()),
        provider_id: Some("x-intern".to_owned()),
        email_verified_at: laravel::now(),
    })
    .await?;

    let social = social::fake().with("x", profile("x-intern", "Intern", Some(&intern.email), Some("intern")));
    let landed = app.get("/auth/x/callback").header("host", "north.example").await;
    landed.assert_redirect_to("/account");
    app.get("/")
        .header("host", "north.example")
        .with_cookies_from(&landed)
        .await
        .assert_ok()
        .assert_see("North Farm");
    drop(social);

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
        profile("x-drew", "Drew Roberts", Some("drew@drewroberts.com"), Some("drew")),
    );
    let home = app.get("/auth/x/callback").await;
    home.assert_redirect_to("/admin");
    let cookie = home.header("set-cookie").unwrap_or_default();
    assert!(!cookie.to_ascii_lowercase().contains("domain="));
    app.get("/")
        .with_cookies_from(&home)
        .await
        .assert_ok()
        .assert_see("CRM run by W3RD Smith");
    app.get("/login")
        .with_cookies_from(&home)
        .await
        .assert_ok()
        .assert_see("Continue with X");
    drop(social);

    Ok(())
}

#[laravel::test]
async fn a_farm_session_stays_on_that_farm_and_a_farm_only_person_leaves_the_crm(
    app: laravel::Application,
) -> laravel::Result<()> {
    let mut owner = user().await?;
    let mut north = team_for(&owner, "North Farm", "north-farm").await?;
    update!(north {
        admin_host: Some("north.example".to_owned())
    })
    .await?;
    update!(owner {
        provider: Some("x".to_owned()),
        provider_id: Some("x-north".to_owned()),
        email_verified_at: laravel::now(),
    })
    .await?;
    let south_owner = user().await?;
    let mut south = team_for(&south_owner, "South Farm", "south-farm").await?;
    update!(south {
        admin_host: Some("south.example".to_owned())
    })
    .await?;

    let social = social::fake().with("x", profile("x-north", "North", Some(&owner.email), Some("north")));
    let page = app.get("/auth/x/callback").header("host", "north.example").await;
    page.assert_redirect_to("/admin");
    app.get("/admin")
        .header("host", "south.example")
        .with_cookies_from(&page)
        .await
        .assert_not_found()
        .assert_dont_see("North Farm");
    drop(social);

    let mut member = user().await?;
    work_in(north.id);
    let invitation = tenancy::invite(&owner, &north, member.email.clone(), InvitationRole::Member).await?;
    tenancy::accept_invitation(&member, invitation.id, &Memory::new(None)).await?;
    update!(member {
        provider: Some("x".to_owned()),
        provider_id: Some("x-member".to_owned()),
        email_verified_at: laravel::now(),
    })
    .await?;
    let social = social::fake().with("x", profile("x-member", "Member", Some(&member.email), Some("member")));
    let left = app.get("/auth/x/callback").await;
    left.assert_redirect_to("/");
    app.get("/admin")
        .with_cookies_from(&left)
        .await
        .assert_redirect_to("/login");
    drop(social);

    Ok(())
}

#[laravel::test]
async fn a_signing_in_user_takes_a_colliding_username_and_the_operator_seat_stays(
    app: laravel::Application,
) -> laravel::Result<()> {
    tenancy::ensure_setup().await?;
    let operator = User::query()
        .filter(User::email.eq("drew@drewroberts.com"))
        .first()
        .await?
        .unwrap();
    assert!(tenancy::is_superadmin(&operator));
    let operator_provider = operator.provider_id.clone();

    let mut holder = user().await?;
    update!(holder {
        username: Some("ada".to_owned())
    })
    .await?;
    let mut taker = user().await?;
    update!(taker {
        provider: Some("x".to_owned()),
        provider_id: Some("x-taker".to_owned()),
        email_verified_at: laravel::now(),
    })
    .await?;
    let team = team_for(&holder, "North Wind", "north-wind").await?;
    let tenant = create!(Tenant {
        team_id: team.id,
        name: "Quiet Brand".to_owned(),
        slug: "quiet-brand".to_owned(),
        tenant_type: TenantType::Member,
        domain: Some("quiet.example".to_owned()),
    })
    .await?;
    let application = create!(Application {
        team_id: team.id,
        tenant_id: tenant.id,
        email: "ada@x.test".to_owned(),
        applicant_name: "Ada".to_owned(),
        specialty: Some("design".to_owned()),
        objective: Some("site".to_owned()),
        form: ApplicationForm::Niche,
        status: ApplicationStatus::Submitted,
        x_username: Some("ada".to_owned()),
    })
    .await?;
    let mail = mail::fake();

    let social = social::fake().with("x", profile("x-taker", "Taker", Some(&taker.email), Some("Ada")));
    app.get("/auth/x/callback").await.assert_redirect();
    drop(social);

    let taker = User::query().find(taker.id).await?.unwrap();
    let holder = User::query().find(holder.id).await?.unwrap();
    assert_eq!(taker.username.as_deref(), Some("ada"));
    assert_eq!(holder.username.as_deref(), Some(format!("ada-{}", holder.id).as_str()));
    assert_eq!(
        Application::query()
            .find(application.id)
            .await?
            .unwrap()
            .x_username
            .as_deref(),
        Some("ada")
    );
    mail.assert_nothing_sent();

    let operator = User::query().find(operator.id).await?.unwrap();
    assert_eq!(operator.email, "drew@drewroberts.com");
    assert_eq!(operator.provider_id, operator_provider);
    assert!(tenancy::is_superadmin(&operator));

    Ok(())
}

#[laravel::test]
async fn a_join_without_a_farm_host_shows_the_landing_and_ends_the_crm_session(
    app: laravel::Application,
) -> laravel::Result<()> {
    let owner = user().await?;
    let mut team = team_for(&owner, "North Wind", "north-wind").await?;
    update!(team {
        join_landing: Some("Welcome aboard.".to_owned())
    })
    .await?;
    let tenant = create!(Tenant {
        team_id: team.id,
        name: "Quiet Brand".to_owned(),
        slug: "quiet-brand".to_owned(),
        tenant_type: TenantType::Member,
        domain: Some("quiet.example".to_owned()),
    })
    .await?;
    let application = create!(Application {
        team_id: team.id,
        tenant_id: tenant.id,
        email: "ada@x.test".to_owned(),
        applicant_name: "Ada".to_owned(),
        specialty: Some("design".to_owned()),
        objective: Some("site".to_owned()),
        form: ApplicationForm::Niche,
        status: ApplicationStatus::Approved,
        tenant_type_at_approval: Some(TenantType::Member),
    })
    .await?;
    let offer = create!(JoinOffer {
        application_id: Some(application.id),
        expires_at: laravel::now().plus(7.days()),
    })
    .await?;
    let applicant = user().await?;

    let joined = app
        .post("/admin/join-offer-completions")
        .acting_as(&applicant)
        .with_session(json!({ "join_offer_id": offer.id }))
        .await;
    joined
        .assert_ok()
        .assert_see("North Wind")
        .assert_see("Welcome aboard.")
        .assert_see("The member role was added.")
        .assert_session_missing("current_team_id");
    app.get("/account")
        .with_cookies_from(&joined)
        .await
        .assert_redirect_to("/login");

    let quiet = team_for(&owner, "South Wind", "south-wind").await?;
    let quiet_tenant = create!(Tenant {
        team_id: quiet.id,
        name: "South Brand".to_owned(),
        slug: "south-brand".to_owned(),
        tenant_type: TenantType::Member,
        domain: Some("south.example".to_owned()),
    })
    .await?;
    let quiet_application = create!(Application {
        team_id: quiet.id,
        tenant_id: quiet_tenant.id,
        email: "bea@x.test".to_owned(),
        applicant_name: "Bea".to_owned(),
        specialty: Some("design".to_owned()),
        objective: Some("site".to_owned()),
        form: ApplicationForm::Niche,
        status: ApplicationStatus::Approved,
        tenant_type_at_approval: Some(TenantType::Member),
    })
    .await?;
    let quiet_offer = create!(JoinOffer {
        application_id: Some(quiet_application.id),
        expires_at: laravel::now().plus(7.days()),
    })
    .await?;
    let bea = user().await?;
    app.post("/admin/join-offer-completions")
        .acting_as(&bea)
        .with_session(json!({ "join_offer_id": quiet_offer.id }))
        .await
        .assert_ok()
        .assert_see("South Wind")
        .assert_see("You joined South Wind.")
        .assert_session_missing("current_team_id");

    Ok(())
}
