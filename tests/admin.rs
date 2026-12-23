#[path = "support.rs"]
mod support;

use app::actions::tenancy::{self, Memory};
use app::models::{Application, ApplicationForm, ApplicationStatus, InvitationRole, Team, TeamRoleName, Tenant, User};
use app::support::tenancy::TenantType;
use laravel::model::{create, update};
use laravel::testing::prelude::*;

use support::{session, team_for, user, work_in};

async fn operator() -> laravel::Result<User> {
    tenancy::ensure_setup().await?;
    Ok(User::query()
        .filter(User::email.eq("drew@drewroberts.com"))
        .first()
        .await?
        .unwrap())
}

async fn primary() -> laravel::Result<Team> {
    Ok(tenancy::primary_team().await?.unwrap())
}

async fn with_role(actor: &User, team: &Team, role: InvitationRole) -> laravel::Result<User> {
    let person = user().await?;
    work_in(team.id);
    let invitation = tenancy::invite(actor, team, person.email.clone(), role).await?;
    tenancy::accept_invitation(&person, invitation.id, &Memory::new(None)).await?;
    Ok(person)
}

async fn make_director(actor: &User, team: &Team, person: &User) -> laravel::Result<()> {
    work_in(team.id);
    tenancy::change_role(actor, team, person, TeamRoleName::Director).await
}

async fn waiting(team: &Team, name: &str, priority: i32) -> laravel::Result<Application> {
    let mut tenant = create!(Tenant {
        team_id: team.id,
        name: format!("{name} brand"),
        slug: name.to_ascii_lowercase().replace(' ', "-"),
        tenant_type: TenantType::Member,
        domain: Some(format!("{}.example", name.to_ascii_lowercase().replace(' ', "-"))),
        priority: priority,
    })
    .await?;
    let _ = &mut tenant;
    create!(Application {
        team_id: team.id,
        tenant_id: tenant.id,
        email: format!("{name}@x.test"),
        applicant_name: name.to_owned(),
        specialty: Some("design".to_owned()),
        objective: Some("site".to_owned()),
        form: ApplicationForm::Niche,
        status: ApplicationStatus::Submitted,
        submitted_at: Some(laravel::now()),
    })
    .await
}

#[laravel::test]
async fn the_homepage_stays_available_to_a_guest_and_a_signed_in_person(
    app: laravel::Application,
) -> laravel::Result<()> {
    app.get("/").await.assert_ok().assert_see("CRM run by W3RD Smith");
    let owner = user().await?;
    let _team = team_for(&owner, "North Wind", "north-wind").await?;

    app.get("/")
        .acting_as(&owner)
        .await
        .assert_ok()
        .assert_see("CRM run by W3RD Smith");

    Ok(())
}

#[laravel::test]
async fn an_intern_is_sent_to_account_and_a_member_sees_only_the_working_team(
    app: laravel::Application,
) -> laravel::Result<()> {
    let lead = operator().await?;
    let home = primary().await?;
    let member = with_role(&lead, &home, InvitationRole::Member).await?;
    let intern = with_role(&lead, &home, InvitationRole::Intern).await?;
    let ours = waiting(&home, "Home Ada", 10).await?;
    let other_owner = user().await?;
    let other = team_for(&other_owner, "South Wind", "south-wind").await?;
    let _secret = waiting(&other, "Secret Ada", 90).await?;

    app.get("/admin")
        .acting_as(&intern)
        .with_session(session(home.id))
        .await
        .assert_redirect_to("/account");
    app.get("/admin")
        .acting_as(&member)
        .with_session(session(home.id))
        .await
        .assert_ok()
        .assert_see(&ours.applicant_name)
        .assert_dont_see("Secret Ada")
        .assert_dont_see("South Wind");

    Ok(())
}

#[laravel::test]
async fn the_frens_dashboard_orders_open_work_and_opening_it_grants_director(
    app: laravel::Application,
) -> laravel::Result<()> {
    let lead = operator().await?;
    let home = primary().await?;
    let director = with_role(&lead, &home, InvitationRole::Member).await?;
    make_director(&lead, &home, &director).await?;
    let low_owner = user().await?;
    let low = team_for(&low_owner, "Low Team", "low-team").await?;
    let high_owner = user().await?;
    let high = team_for(&high_owner, "High Team", "high-team").await?;
    let _older = waiting(&low, "Older Ada", 10).await?;
    app.travel(2.seconds());
    let newer = waiting(&high, "Newer Ada", 80).await?;

    let page = app
        .get("/admin")
        .acting_as(&director)
        .with_session(session(home.id))
        .await;
    page.assert_ok().assert_see("Newer Ada").assert_see("Older Ada");
    let html = page.text();
    assert!(html.find("Newer Ada").unwrap() < html.find("Older Ada").unwrap());

    let opened = app
        .get(format!("/admin/applications/{}", newer.id))
        .acting_as(&director)
        .with_cookies_from(&page)
        .await;
    opened.assert_redirect();
    app.get(format!("/admin/applications/{}", newer.id))
        .acting_as(&director)
        .with_cookies_from(&opened)
        .await
        .assert_ok()
        .assert_see("Newer Ada");
    assert_eq!(
        tenancy::live_role(&director, high.id).await?,
        Some(TeamRoleName::Director)
    );
    let high = Team::query().find(high.id).await?.unwrap();
    assert_eq!(high.chairman_id, i64::try_from(high_owner.id).unwrap());
    assert!(high.cmo_id.is_none());

    Ok(())
}

#[laravel::test]
async fn a_guessed_application_grants_no_role_and_the_platform_list_does_not_either(
    app: laravel::Application,
) -> laravel::Result<()> {
    let lead = operator().await?;
    let home = primary().await?;
    let other_owner = user().await?;
    let other = team_for(&other_owner, "Hidden Team", "hidden-team").await?;
    let secret = waiting(&other, "Guessed Ada", 10).await?;
    work_in(other.id);
    tenancy::pause_team(&lead, other.clone()).await?;

    app.get(format!("/admin/applications/{}", secret.id))
        .acting_as(&lead)
        .with_session(session(home.id))
        .await
        .assert_not_found()
        .assert_dont_see("Guessed Ada")
        .assert_dont_see("Hidden Team");
    assert!(tenancy::live_role(&lead, other.id).await?.is_none());

    app.get(format!("/admin/teams/{}", other.slug))
        .acting_as(&lead)
        .with_session(session(home.id))
        .await
        .assert_ok();
    assert!(tenancy::live_role(&lead, other.id).await?.is_none());

    Ok(())
}

#[laravel::test]
async fn a_farm_host_renders_its_own_home(app: laravel::Application) -> laravel::Result<()> {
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
        .assert_see("Sign in")
        .assert_dont_see("CRM run by W3RD Smith");

    Ok(())
}
