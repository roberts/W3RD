#[path = "support.rs"]
mod support;

use app::actions::tenancy::{self, Memory};
use app::mail::application_received::ApplicationReceived;
use app::mail::email_verification::EmailVerificationMail;
use app::models::{
    Application, ApplicationForm, ApplicationStatus, EmailVerification, Enrollment, InvitationRole, JoinOffer, Team,
    TeamRoleName, TeamType, Tenant, User,
};
use app::support::tenancy::TenantType;
use laravel::auth::social;
use laravel::mail;
use laravel::model::{create, update};
use laravel::testing::prelude::*;
use laravel::time::ToSpan;

use support::{from_matches, session, team_for, user, work_in};

const HOST: &str = "north.example";

fn fields(pairs: &[(&str, &str)]) -> Vec<(String, String)> {
    pairs
        .iter()
        .map(|(key, value)| ((*key).to_owned(), (*value).to_owned()))
        .collect()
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

async fn add_role(actor: &User, team: &Team, role: InvitationRole) -> laravel::Result<User> {
    let person = user().await?;
    work_in(team.id);
    let invitation = tenancy::invite(actor, team, person.email.clone(), role).await?;
    tenancy::accept_invitation(&person, invitation.id, &Memory::new(None)).await?;
    Ok(person)
}

async fn link(person: &mut User, provider_id: &str) -> laravel::Result<()> {
    update!(person {
        provider: Some("x".to_owned()),
        provider_id: Some(provider_id.to_owned()),
        email_verified_at: laravel::now(),
    })
    .await?;
    Ok(())
}

async fn open_farm(owner: &User, name: &str, slug: &str, host: &str) -> laravel::Result<(Team, Tenant)> {
    let mut farm = team_for(owner, name, slug).await?;
    let tenant = create!(Tenant {
        team_id: farm.id,
        name: format!("{name} launch"),
        slug: format!("{slug}-launch"),
        tenant_type: TenantType::Founding,
        domain: None::<String>,
        priority: 10,
    })
    .await?;
    update!(farm {
        admin_host: Some(host.to_owned()),
        enrollment: Enrollment::Open,
        launch_tenant_id: Some(tenant.id),
        login_blurb: Some("Bring the work.".to_owned()),
    })
    .await?;
    let farm = Team::query().find(farm.id).await?.unwrap();
    Ok((farm, tenant))
}

#[laravel::test]
async fn an_open_farm_enrolls_an_intern_and_does_not_demote_a_member_or_director(
    app: laravel::Application,
) -> laravel::Result<()> {
    let owner = user().await?;
    let (farm, _) = open_farm(&owner, "North Farm", "north-farm", HOST).await?;
    let before = User::query().count().await?;
    let social = social::fake().with("x", profile("x-ada", "Ada", Some("ada@x.test"), Some("ada")));
    let first = app.get("/auth/x/callback").header("host", HOST).await;
    first.assert_redirect_to("/account");
    drop(social);
    assert_eq!(User::query().count().await?, before + 1);
    let intern = User::query()
        .filter(User::email.eq("ada@x.test"))
        .first()
        .await?
        .unwrap();
    assert_eq!(tenancy::live_role(&intern, farm.id).await?, Some(TeamRoleName::Intern));
    app.get("/account")
        .with_cookies_from(&first)
        .header("host", HOST)
        .await
        .assert_ok()
        .assert_see("ada@x.test");

    let social = social::fake().with("x", profile("x-ada", "Ada", Some("ada@x.test"), Some("ada")));
    app.get("/auth/x/callback")
        .header("host", HOST)
        .await
        .assert_redirect_to("/account");
    drop(social);
    assert_eq!(User::query().count().await?, before + 1);
    assert_eq!(tenancy::live_role(&intern, farm.id).await?, Some(TeamRoleName::Intern));

    let mut member = add_role(&owner, &farm, InvitationRole::Member).await?;
    link(&mut member, "x-member").await?;
    let social = social::fake().with("x", profile("x-member", "Member", Some(&member.email), None));
    app.get("/auth/x/callback")
        .header("host", HOST)
        .await
        .assert_redirect_to("/admin");
    drop(social);
    assert_eq!(tenancy::live_role(&member, farm.id).await?, Some(TeamRoleName::Member));

    let mut director = owner;
    link(&mut director, "x-director").await?;
    let social = social::fake().with("x", profile("x-director", "Director", Some(&director.email), None));
    app.get("/auth/x/callback")
        .header("host", HOST)
        .await
        .assert_redirect_to("/admin");
    drop(social);
    assert_eq!(
        tenancy::live_role(&director, farm.id).await?,
        Some(TeamRoleName::Director)
    );

    Ok(())
}

#[laravel::test]
async fn a_paused_or_closed_farm_enrolls_nobody_and_current_people_still_enter(
    app: laravel::Application,
) -> laravel::Result<()> {
    let owner = user().await?;
    let (mut farm, _) = open_farm(&owner, "North Farm", "north-farm", HOST).await?;
    update!(farm {
        suspended_at: laravel::now()
    })
    .await?;
    let before = User::query().count().await?;
    let social = social::fake().with("x", profile("x-stranger", "Stranger", Some("new@x.test"), None));
    app.get("/auth/x/callback")
        .header("host", HOST)
        .await
        .assert_redirect_to("/");
    drop(social);
    assert_eq!(User::query().count().await?, before);
    assert!(
        User::query()
            .filter(User::email.eq("new@x.test"))
            .first()
            .await?
            .is_none()
    );

    update!(farm {
        suspended_at: None::<laravel::time::Timestamp>
    })
    .await?;
    let mut member = add_role(&owner, &farm, InvitationRole::Member).await?;
    link(&mut member, "x-member").await?;
    let mut intern = add_role(&owner, &farm, InvitationRole::Intern).await?;
    link(&mut intern, "x-intern").await?;
    update!(farm {
        deleted_at: laravel::now()
    })
    .await?;

    let social = social::fake().with("x", profile("x-closed", "Closed", Some("closed@x.test"), None));
    app.get("/auth/x/callback")
        .header("host", HOST)
        .await
        .assert_redirect_to("/");
    drop(social);
    assert!(
        User::query()
            .filter(User::email.eq("closed@x.test"))
            .first()
            .await?
            .is_none()
    );

    let social = social::fake().with("x", profile("x-member", "Member", Some(&member.email), None));
    let page = app.get("/auth/x/callback").header("host", HOST).await;
    page.assert_redirect_to("/admin");
    drop(social);
    app.get("/admin")
        .header("host", HOST)
        .with_cookies_from(&page)
        .await
        .assert_ok()
        .assert_see("North Farm");
    assert_eq!(tenancy::live_role(&member, farm.id).await?, Some(TeamRoleName::Member));

    let social = social::fake().with("x", profile("x-intern", "Intern", Some(&intern.email), None));
    app.get("/auth/x/callback")
        .header("host", HOST)
        .await
        .assert_redirect_to("/account");
    drop(social);
    app.get("/admin")
        .acting_as(&intern)
        .header("host", HOST)
        .await
        .assert_redirect_to("/account");

    Ok(())
}

#[laravel::test]
async fn a_missing_email_creates_a_user_only_after_the_same_x_account_opens_the_link(
    app: laravel::Application,
) -> laravel::Result<()> {
    let owner = user().await?;
    let (farm, _) = open_farm(&owner, "North Farm", "north-farm", HOST).await?;
    let before = User::query().count().await?;
    let social = social::fake().with("x", profile("x-ada", "Ada", None, Some("ada")));
    let started = app.get("/auth/x/callback").header("host", HOST).await;
    started.assert_redirect_to("/apply/email");
    drop(social);
    assert_eq!(User::query().count().await?, before);

    app.get("/apply/email")
        .header("host", HOST)
        .with_cookies_from(&started)
        .await
        .assert_ok()
        .assert_see("email");

    let mail = mail::fake();
    let posted = app
        .post("/apply/email")
        .header("host", HOST)
        .with_cookies_from(&started)
        .form([("email", "ada@x.test")])
        .await;
    posted.assert_redirect();
    assert_eq!(EmailVerification::query().count().await?, 1);
    mail.assert_queued_where::<EmailVerificationMail>(|email| from_matches(email) && email.has_to("ada@x.test"));
    let url = mail.queued::<EmailVerificationMail>()[0].mailable().verify_url.clone();

    let opened = app.get(&url).with_cookies_from(&posted).await;
    opened.assert_redirect_to("/account");
    let created = User::query()
        .filter(User::email.eq("ada@x.test"))
        .first()
        .await?
        .unwrap();
    assert_eq!(created.provider_id.as_deref(), Some("x-ada"));
    assert_eq!(tenancy::live_role(&created, farm.id).await?, Some(TeamRoleName::Intern));
    assert!(EmailVerification::query().first().await?.unwrap().consumed_at.is_some());

    app.get(&url).header("host", HOST).await.assert_ok().assert_see("email");
    assert_eq!(User::query().filter(User::email.eq("ada@x.test")).count().await?, 1);

    Ok(())
}

#[laravel::test]
async fn a_verification_without_the_session_waits_for_the_same_x_account(
    app: laravel::Application,
) -> laravel::Result<()> {
    let owner = user().await?;
    let _farm = open_farm(&owner, "North Farm", "north-farm", HOST).await?;
    let social = social::fake().with("x", profile("x-ada", "Ada", None, Some("ada")));
    let started = app.get("/auth/x/callback").header("host", HOST).await;
    drop(social);
    let mail = mail::fake();
    app.post("/apply/email")
        .header("host", HOST)
        .with_cookies_from(&started)
        .form([("email", "ada@x.test")])
        .await
        .assert_redirect();
    let url = mail.queued::<EmailVerificationMail>()[0].mailable().verify_url.clone();

    let cold = app.get(&url).await;
    cold.assert_redirect_to("/auth/x/redirect");
    assert!(
        User::query()
            .filter(User::email.eq("ada@x.test"))
            .first()
            .await?
            .is_none()
    );

    let social = social::fake().with("x", profile("x-other", "Other", Some("other@x.test"), Some("other")));
    app.get("/auth/x/callback")
        .with_cookies_from(&cold)
        .header("host", HOST)
        .await
        .assert_redirect_to("/login");
    drop(social);
    assert!(
        User::query()
            .filter(User::email.eq("ada@x.test"))
            .first()
            .await?
            .is_none()
    );

    let social = social::fake().with("x", profile("x-ada", "Ada", None, Some("ada")));
    app.get("/auth/x/callback")
        .with_cookies_from(&cold)
        .header("host", HOST)
        .await
        .assert_redirect_to("/account");
    drop(social);
    let created = User::query()
        .filter(User::email.eq("ada@x.test"))
        .first()
        .await?
        .unwrap();
    assert_eq!(created.provider_id.as_deref(), Some("x-ada"));

    Ok(())
}

#[laravel::test]
async fn an_email_already_on_another_x_account_is_refused_and_an_expired_link_creates_nobody(
    app: laravel::Application,
) -> laravel::Result<()> {
    let owner = user().await?;
    let _farm = open_farm(&owner, "North Farm", "north-farm", HOST).await?;
    let mut holder = user().await?;
    link(&mut holder, "x-holder").await?;
    let social = social::fake().with("x", profile("x-ada", "Ada", None, None));
    let started = app.get("/auth/x/callback").header("host", HOST).await;
    drop(social);
    let mail = mail::fake();
    app.post("/apply/email")
        .header("host", HOST)
        .with_cookies_from(&started)
        .form([("email", holder.email.as_str())])
        .await
        .assert_invalid(&["email"]);
    assert_eq!(EmailVerification::query().count().await?, 0);
    mail.assert_not_sent::<EmailVerificationMail>();

    let verification = create!(EmailVerification {
        provider: "x".to_owned(),
        provider_id: "x-late".to_owned(),
        name: "Late".to_owned(),
        email: "late@x.test".to_owned(),
        expires_at: laravel::now().plus(24.hours()).timestamp(),
    })
    .await?;
    let url = laravel::url::temporary_signed_route(
        app::http::handlers::email_verifications::show,
        laravel::now().plus(7.days()),
        verification.id,
    )?;
    app.travel(25.hours());
    let before = User::query().count().await?;
    app.get(&url).await.assert_ok().assert_see("email");
    assert_eq!(User::query().count().await?, before);
    assert!(
        User::query()
            .filter(User::email.eq("late@x.test"))
            .first()
            .await?
            .is_none()
    );

    Ok(())
}

#[laravel::test]
async fn apply_routes_on_the_crm_host_are_not_found_and_send_no_mail(app: laravel::Application) -> laravel::Result<()> {
    let mail = mail::fake();
    app.get("/apply").await.assert_not_found();
    app.post("/apply")
        .form(fields(&[
            ("team_name", "Child Wind"),
            ("team_slug", "child-wind"),
            ("pitch", "A pitch"),
        ]))
        .await
        .assert_not_found();
    app.get("/apply/email").await.assert_not_found();
    app.post("/apply/email")
        .form([("email", "ada@x.test")])
        .await
        .assert_not_found();
    mail.assert_not_sent::<EmailVerificationMail>();
    mail.assert_not_sent::<ApplicationReceived>();

    Ok(())
}

#[laravel::test]
async fn a_signed_in_person_stores_one_launch_and_a_taken_short_name_stores_nothing(
    app: laravel::Application,
) -> laravel::Result<()> {
    let owner = user().await?;
    let (farm, tenant) = open_farm(&owner, "North Farm", "north-farm", HOST).await?;
    let (south, _) = open_farm(&owner, "South Farm", "south-farm", "south.example").await?;
    let _taken = team_for(&user().await?, "Taken Wind", "taken-wind").await?;
    let _same_name = team_for(&user().await?, "Same Wind", "same-wind").await?;
    let mut applicant = add_role(&owner, &farm, InvitationRole::Intern).await?;
    link(&mut applicant, "x-applicant").await?;
    let mail = mail::fake();

    app.get("/apply")
        .header("host", HOST)
        .await
        .assert_redirect_to("/login");
    app.get("/apply")
        .acting_as(&applicant)
        .header("host", HOST)
        .await
        .assert_ok()
        .assert_see("Display name")
        .assert_see("Short name")
        .assert_see("Pitch")
        .assert_dont_see_html("name=\"email\"");

    app.post("/apply")
        .acting_as(&applicant)
        .header("host", HOST)
        .form(fields(&[
            ("team_name", "Child Wind"),
            ("team_slug", "taken-wind"),
            ("pitch", "A pitch"),
        ]))
        .await
        .assert_invalid(&["team_slug"]);
    assert_eq!(Application::query().count().await?, 0);

    app.post("/apply")
        .acting_as(&applicant)
        .header("host", HOST)
        .form(fields(&[
            ("team_name", "Same Wind"),
            ("team_slug", "fresh-wind"),
            ("pitch", "A pitch"),
        ]))
        .await
        .assert_redirect();
    let stored = Application::query().first().await?.unwrap();
    assert_eq!(stored.status, ApplicationStatus::Submitted);
    assert_eq!(stored.form, ApplicationForm::Launch);
    assert_eq!(stored.team_id, farm.id);
    assert_eq!(stored.tenant_id, tenant.id);
    assert_eq!(stored.user_id, Some(i64::try_from(applicant.id).unwrap()));
    assert_eq!(stored.applicant_name, applicant.name);
    assert_eq!(stored.email, applicant.email);
    assert_eq!(stored.team_name.as_deref(), Some("Same Wind"));
    assert_eq!(stored.team_slug.as_deref(), Some("fresh-wind"));
    assert!(stored.submitted_at.is_some());
    assert!(stored.specialty.is_none());
    mail.assert_queued_times::<ApplicationReceived>(1);
    mail.assert_queued_where::<ApplicationReceived>(|email| {
        from_matches(email)
            && email.has_to(&applicant.email)
            && email
                .html()
                .unwrap_or("")
                .contains("We received your application to North Farm. It is in review.")
            && !email.html().unwrap_or("").contains("Same Wind")
    });

    app.post("/apply")
        .acting_as(&applicant)
        .header("host", HOST)
        .form(fields(&[
            ("team_name", "Another Wind"),
            ("team_slug", "another-wind"),
            ("pitch", "Again"),
        ]))
        .await
        .assert_invalid(&["team_name"]);
    assert_eq!(Application::query().count().await?, 1);

    app.post("/apply")
        .acting_as(&applicant)
        .header("host", "south.example")
        .form(fields(&[
            ("team_name", "South Child"),
            ("team_slug", "south-child"),
            ("pitch", "The other farm"),
        ]))
        .await
        .assert_redirect();
    assert_eq!(
        Application::query()
            .filter(Application::team_id.eq(south.id))
            .count()
            .await?,
        1
    );
    mail.assert_queued_times::<ApplicationReceived>(2);

    Ok(())
}

#[laravel::test]
async fn approval_opens_one_founded_team_and_a_second_launch_waits_until_that_child_is_closed(
    app: laravel::Application,
) -> laravel::Result<()> {
    let owner = user().await?;
    let (farm, tenant) = open_farm(&owner, "North Farm", "north-farm", HOST).await?;
    let applicant = add_role(&owner, &farm, InvitationRole::Intern).await?;
    let mail = mail::fake();
    app.post("/apply")
        .acting_as(&applicant)
        .header("host", HOST)
        .form(fields(&[
            ("team_name", "Child Wind"),
            ("team_slug", "draft-wind"),
            ("pitch", "A pitch"),
        ]))
        .await
        .assert_redirect();
    let application = Application::query().first().await?.unwrap();
    let teams_before = Team::query().count().await?;

    let _blocking = team_for(&user().await?, "Blocking Wind", "final-wind").await?;
    app.post(format!("/admin/application-approvals/{}", application.id))
        .acting_as(&owner)
        .with_session(session(farm.id))
        .form([("team_slug", "final-wind")])
        .await
        .assert_invalid(&["team_slug"]);
    assert_eq!(
        Application::query().find(application.id).await?.unwrap().status,
        ApplicationStatus::Submitted
    );
    assert_eq!(Team::query().count().await?, teams_before + 1);

    app.post(format!("/admin/application-approvals/{}", application.id))
        .acting_as(&owner)
        .with_session(session(farm.id))
        .form([("team_slug", "child-wind")])
        .await
        .assert_redirect();
    let joined = Application::query().find(application.id).await?.unwrap();
    assert_eq!(joined.status, ApplicationStatus::Joined);
    assert_eq!(joined.team_slug.as_deref(), Some("child-wind"));
    assert!(joined.joined_at.is_some());
    assert_eq!(joined.decided_by_user_id, Some(i64::try_from(owner.id).unwrap()));
    let child = Team::query()
        .filter(Team::slug.eq("child-wind"))
        .first()
        .await?
        .unwrap();
    assert_eq!(child.team_type, TeamType::Founded);
    assert_eq!(child.enrollment, Enrollment::InviteOnly);
    assert_eq!(child.chairman_id, i64::try_from(applicant.id).unwrap());
    assert!(child.cmo_id.is_none());
    assert_eq!(child.source_tenant_id, Some(tenant.id));
    assert!(child.admin_host.is_none());
    assert_eq!(
        tenancy::live_role(&applicant, child.id).await?,
        Some(TeamRoleName::Director)
    );
    assert_eq!(
        tenancy::live_role(&applicant, farm.id).await?,
        Some(TeamRoleName::Intern)
    );
    assert_eq!(
        JoinOffer::query()
            .filter(JoinOffer::application_id.eq(application.id))
            .count()
            .await?,
        0
    );
    mail.assert_queued_times::<ApplicationReceived>(1);

    app.patch("/admin/team")
        .acting_as(&applicant)
        .with_session(session(child.id))
        .form(fields(&[
            ("name", "Renamed Too Soon"),
            ("slug", "renamed-too-soon"),
            ("enrollment", "open"),
        ]))
        .await
        .assert_invalid(&["enrollment"]);
    app.patch("/admin/team")
        .acting_as(&applicant)
        .with_session(session(child.id))
        .form(fields(&[
            ("name", "Renamed Too Soon"),
            ("slug", "renamed-too-soon"),
            ("login_blurb", "A blurb"),
        ]))
        .await
        .assert_invalid(&["login_blurb"]);
    app.patch("/admin/team")
        .acting_as(&applicant)
        .with_session(session(child.id))
        .form(fields(&[
            ("name", "Renamed Too Soon"),
            ("slug", "renamed-too-soon"),
            ("admin_host", "child.example"),
        ]))
        .await
        .assert_invalid(&["admin_host"]);
    assert_eq!(Team::query().find(child.id).await?.unwrap().name, "Child Wind");

    app.patch("/admin/team")
        .acting_as(&applicant)
        .with_session(session(child.id))
        .form(fields(&[
            ("name", "Renamed Wind"),
            ("slug", "renamed-wind"),
            ("address", "Notes.Example"),
            ("join_landing", "See you on the team."),
        ]))
        .await
        .assert_redirect();
    let mut child = Team::query().find(child.id).await?.unwrap();
    assert_eq!(child.name, "Renamed Wind");
    assert_eq!(child.slug, "renamed-wind");
    assert_eq!(child.address.as_deref(), Some("notes.example"));
    assert_eq!(child.join_landing.as_deref(), Some("See you on the team."));
    assert_eq!(child.enrollment, Enrollment::InviteOnly);
    assert!(child.admin_host.is_none());
    assert!(child.login_blurb.is_none());

    app.post("/apply")
        .acting_as(&applicant)
        .header("host", HOST)
        .form(fields(&[
            ("team_name", "Second Wind"),
            ("team_slug", "second-wind"),
            ("pitch", "Too soon"),
        ]))
        .await
        .assert_invalid(&["team_slug"]);
    update!(child {
        suspended_at: laravel::now()
    })
    .await?;
    app.post("/apply")
        .acting_as(&applicant)
        .header("host", HOST)
        .form(fields(&[
            ("team_name", "Second Wind"),
            ("team_slug", "second-wind"),
            ("pitch", "Still paused"),
        ]))
        .await
        .assert_invalid(&["team_slug"]);
    update!(child {
        suspended_at: None::<laravel::time::Timestamp>
    })
    .await?;

    app.delete(format!("/teams/{}", child.slug))
        .acting_as(&applicant)
        .with_session(session(child.id))
        .await
        .assert_redirect();
    let closed = Team::query().find(child.id).await?.unwrap();
    assert!(closed.deleted_at.is_some());
    assert_eq!(closed.slug, "renamed-wind");

    app.post("/apply")
        .acting_as(&applicant)
        .header("host", HOST)
        .form(fields(&[
            ("team_name", "Second Wind"),
            ("team_slug", "renamed-wind"),
            ("pitch", "Old slug"),
        ]))
        .await
        .assert_invalid(&["team_slug"]);
    app.post("/apply")
        .acting_as(&applicant)
        .header("host", HOST)
        .form(fields(&[
            ("team_name", "Second Wind"),
            ("team_slug", "second-wind"),
            ("pitch", "After close"),
        ]))
        .await
        .assert_redirect();
    let second = Application::query()
        .filter(Application::team_slug.eq("second-wind"))
        .first()
        .await?
        .unwrap();
    app.post(format!("/admin/application-approvals/{}", second.id))
        .acting_as(&owner)
        .with_session(session(farm.id))
        .await
        .assert_redirect();
    assert!(
        Team::query()
            .filter(Team::slug.eq("second-wind"))
            .first()
            .await?
            .is_some()
    );
    assert!(Team::query().find(child.id).await?.unwrap().deleted_at.is_some());

    let mut launch_tenant = Tenant::query().find(tenant.id).await?.unwrap();
    update!(launch_tenant {
        domain: Some("launch.example".to_owned())
    })
    .await?;
    let before = Application::query().count().await?;
    app.get("/forms/launch.example/design")
        .header("origin", "https://launch.example")
        .await
        .assert_ok()
        .assert_see("This form is unavailable.");
    assert_eq!(Application::query().count().await?, before);

    Ok(())
}

#[laravel::test]
async fn declining_a_shelved_launch_creates_no_team_and_sends_no_second_receipt(
    app: laravel::Application,
) -> laravel::Result<()> {
    let owner = user().await?;
    let (farm, _) = open_farm(&owner, "North Farm", "north-farm", HOST).await?;
    let applicant = add_role(&owner, &farm, InvitationRole::Intern).await?;
    let mail = mail::fake();
    app.post("/apply")
        .acting_as(&applicant)
        .header("host", HOST)
        .form(fields(&[
            ("team_name", "Child Wind"),
            ("team_slug", "child-wind"),
            ("pitch", "A pitch"),
        ]))
        .await
        .assert_redirect();
    let application = Application::query().first().await?.unwrap();
    app.post(format!("/admin/application-shelves/{}", application.id))
        .acting_as(&owner)
        .with_session(session(farm.id))
        .await
        .assert_redirect();
    app.post("/apply")
        .acting_as(&applicant)
        .header("host", HOST)
        .form(fields(&[
            ("team_name", "Other Wind"),
            ("team_slug", "other-wind"),
            ("pitch", "Still waiting"),
        ]))
        .await
        .assert_invalid(&["team_name"]);

    let teams = Team::query().count().await?;
    app.post(format!("/admin/application-declines/{}", application.id))
        .acting_as(&owner)
        .with_session(session(farm.id))
        .await
        .assert_redirect();
    let declined = Application::query().find(application.id).await?.unwrap();
    assert_eq!(declined.status, ApplicationStatus::Declined);
    assert_eq!(declined.decided_by_user_id, Some(i64::try_from(owner.id).unwrap()));
    assert!(declined.decided_at.is_some());
    assert_eq!(Team::query().count().await?, teams);
    assert!(
        Team::query()
            .filter(Team::slug.eq("child-wind"))
            .first()
            .await?
            .is_none()
    );
    mail.assert_queued_times::<ApplicationReceived>(1);

    Ok(())
}
