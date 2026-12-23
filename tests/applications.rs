#[path = "support.rs"]
mod support;

use app::actions::tenancy::{self, Memory};
use app::mail::application_approved::ApplicationApproved;
use app::models::{Application, ApplicationForm, ApplicationStatus, JoinOffer, Team, TeamRoleName, Tenant, User};
use app::support::tenancy::TenantType;
use laravel::mail;
use laravel::model::create;
use laravel::queue;
use laravel::testing::prelude::*;
use serde_json::json;

use support::{session, team_for, user, work_in};

async fn operator() -> laravel::Result<User> {
    tenancy::ensure_setup().await?;
    Ok(User::query()
        .filter(User::email.eq("drew@drewroberts.com"))
        .first()
        .await?
        .unwrap())
}

async fn person(owner: &User, team: &Team, role: app::models::InvitationRole) -> laravel::Result<User> {
    let person = user().await?;
    work_in(team.id);
    let invitation = tenancy::invite(owner, team, person.email.clone(), role).await?;
    tenancy::accept_invitation(&person, invitation.id, &Memory::new(None)).await?;
    Ok(person)
}

async fn tenant_for(team: &Team, name: &str, slug: &str) -> laravel::Result<Tenant> {
    create!(Tenant {
        team_id: team.id,
        name: name.to_owned(),
        slug: slug.to_owned(),
        tenant_type: TenantType::Member,
        domain: Some(format!("{slug}.example")),
    })
    .await
}

async fn application_for(
    team: &Team,
    tenant: &Tenant,
    email: &str,
    name: &str,
    status: ApplicationStatus,
) -> laravel::Result<Application> {
    create!(Application {
        team_id: team.id,
        tenant_id: tenant.id,
        email: email.to_owned(),
        applicant_name: name.to_owned(),
        specialty: Some("design".to_owned()),
        objective: Some("site".to_owned()),
        form: ApplicationForm::Niche,
        status: status,
        brief: Some("A stored brief".to_owned()),
        step_two_answers: Some(json!([{"key": "timeline", "label": "Timeline", "value": "soon"}])),
        x_username: Some("kept-handle".to_owned()),
    })
    .await
}

#[laravel::test]
async fn every_role_can_read_the_working_team_and_only_the_owner_decides(
    app: laravel::Application,
) -> laravel::Result<()> {
    let owner = user().await?;
    let team = team_for(&owner, "North Wind", "north-wind").await?;
    let member = person(&owner, &team, app::models::InvitationRole::Member).await?;
    let intern = person(&owner, &team, app::models::InvitationRole::Intern).await?;
    let tenant = tenant_for(&team, "Quiet Brand", "quiet-brand").await?;
    let started = application_for(
        &team,
        &tenant,
        "start@x.test",
        "Started Ada",
        ApplicationStatus::Started,
    )
    .await?;
    let submitted = application_for(
        &team,
        &tenant,
        "ada@x.test",
        "Submitted Ada",
        ApplicationStatus::Submitted,
    )
    .await?;
    let elsewhere_owner = user().await?;
    let elsewhere = team_for(&elsewhere_owner, "South Wind", "south-wind").await?;
    let secret = application_for(
        &elsewhere,
        &tenant_for(&elsewhere, "Secret Brand", "secret-brand").await?,
        "secret@x.test",
        "Secret Ada",
        ApplicationStatus::Submitted,
    )
    .await?;
    let operator = operator().await?;

    app.get("/admin/applications").await.assert_redirect_to("/login");

    for viewer in [&owner, &member] {
        app.get("/admin/applications")
            .acting_as(viewer)
            .with_session(session(team.id))
            .await
            .assert_ok()
            .assert_see("Started Ada")
            .assert_see("Submitted Ada")
            .assert_see("Quiet Brand")
            .assert_see("started")
            .assert_dont_see("Secret Ada");
    }
    app.get("/admin/applications")
        .acting_as(&intern)
        .with_session(session(team.id))
        .await
        .assert_redirect_to("/account");

    app.get(format!("/admin/applications/{}", submitted.id))
        .acting_as(&member)
        .with_session(session(team.id))
        .await
        .assert_ok()
        .assert_see("niche")
        .assert_see("Timeline")
        .assert_see("soon")
        .assert_see("A stored brief")
        .assert_see("kept-handle");

    app.get(format!("/admin/applications/{}", started.id))
        .acting_as(&owner)
        .with_session(session(team.id))
        .await
        .assert_ok()
        .assert_dont_see("Approve");

    app.get(format!("/admin/applications/{}", secret.id))
        .acting_as(&owner)
        .with_session(session(team.id))
        .await
        .assert_not_found()
        .assert_dont_see("Secret Ada");
    app.get(format!("/admin/applications/{}", submitted.id))
        .acting_as(&operator)
        .with_session(session(team.id))
        .await
        .assert_not_found()
        .assert_dont_see("Submitted Ada");

    for path in [
        "application-approvals",
        "application-declines",
        "application-join-offers",
    ] {
        app.post(format!("/admin/{path}/{}", submitted.id))
            .acting_as(&member)
            .with_session(session(team.id))
            .await
            .assert_forbidden();
        app.post(format!("/admin/{path}/{}", submitted.id))
            .acting_as(&intern)
            .with_session(session(team.id))
            .await
            .assert_redirect_to("/account");
    }
    app.post(format!("/admin/application-approvals/{}", secret.id))
        .acting_as(&owner)
        .with_session(session(team.id))
        .await
        .assert_not_found()
        .assert_dont_see("Secret Ada");

    Ok(())
}

#[laravel::test]
async fn the_owner_approves_once_declines_without_mail_and_can_send_a_new_link(
    app: laravel::Application,
) -> laravel::Result<()> {
    let owner = user().await?;
    let team = team_for(&owner, "North Wind", "north-wind").await?;
    let member = person(&owner, &team, app::models::InvitationRole::Member).await?;
    let tenant = tenant_for(&team, "Quiet Brand", "quiet-brand").await?;
    let started = application_for(
        &team,
        &tenant,
        "start@x.test",
        "Started Ada",
        ApplicationStatus::Started,
    )
    .await?;
    let submitted = application_for(
        &team,
        &tenant,
        "ada@x.test",
        "Submitted Ada",
        ApplicationStatus::Submitted,
    )
    .await?;
    let declined = application_for(
        &team,
        &tenant,
        "no@x.test",
        "Declined Ada",
        ApplicationStatus::Submitted,
    )
    .await?;
    let mail = mail::fake();
    let queue = queue::fake();
    let users_before = User::query().count().await?;

    app.post(format!("/admin/application-approvals/{}", started.id))
        .acting_as(&owner)
        .with_session(session(team.id))
        .await
        .assert_redirect();
    assert_eq!(
        Application::query().find(started.id).await?.unwrap().status,
        ApplicationStatus::Started
    );

    app.post(format!("/admin/application-approvals/{}", submitted.id))
        .acting_as(&owner)
        .with_session(session(team.id))
        .header("hx-request", "true")
        .await
        .assert_ok()
        .assert_see("approved")
        .assert_see(owner.name.as_str());

    let approved = Application::query().find(submitted.id).await?.unwrap();
    assert_eq!(approved.status, ApplicationStatus::Approved);
    assert_eq!(approved.decided_by_user_id, Some(i64::try_from(owner.id).unwrap()));
    assert!(approved.decided_at.is_some());
    assert_eq!(approved.tenant_type_at_approval, Some(TenantType::Member));
    let offer = JoinOffer::query()
        .filter(JoinOffer::application_id.eq(approved.id))
        .first()
        .await?
        .unwrap();
    assert!(offer.replaced_at.is_none());
    assert!(offer.consumed_at.is_none());
    assert!(offer.invitation_id.is_none());
    mail.assert_queued_where::<ApplicationApproved>(|email| {
        let html = email.html().unwrap_or("");
        email.has_to("ada@x.test")
            && email.subject().contains("North Wind")
            && html.contains("Quiet Brand")
            && html.contains("North Wind")
            && html.contains("/join-offers/")
            && !html.contains("South")
    });

    work_in(team.id);
    tenancy::change_role(&owner, &team, &member, TeamRoleName::Director).await?;
    app.post(format!("/admin/application-approvals/{}", submitted.id))
        .acting_as(&member)
        .with_session(session(team.id))
        .await
        .assert_redirect();
    let still = Application::query().find(submitted.id).await?.unwrap();
    assert_eq!(still.decided_by_user_id, approved.decided_by_user_id);
    assert_eq!(still.decided_at, approved.decided_at);
    mail.assert_queued_times::<ApplicationApproved>(1);

    app.post(format!("/admin/application-declines/{}", declined.id))
        .acting_as(&owner)
        .with_session(session(team.id))
        .await
        .assert_redirect();
    let declined = Application::query().find(declined.id).await?.unwrap();
    assert_eq!(declined.status, ApplicationStatus::Declined);
    assert_eq!(declined.decided_by_user_id, Some(i64::try_from(owner.id).unwrap()));
    assert!(declined.decided_at.is_some());
    assert!(
        JoinOffer::query()
            .filter(JoinOffer::application_id.eq(declined.id))
            .first()
            .await?
            .is_none()
    );
    assert_eq!(User::query().count().await?, users_before);
    mail.assert_queued_times::<ApplicationApproved>(1);

    app.post(format!("/admin/application-join-offers/{}", submitted.id))
        .acting_as(&owner)
        .with_session(session(team.id))
        .await
        .assert_redirect();
    let replaced = JoinOffer::query().find(offer.id).await?.unwrap();
    assert!(replaced.replaced_at.is_some());
    let fresh = JoinOffer::query()
        .filter(JoinOffer::application_id.eq(submitted.id) & JoinOffer::replaced_at.is_null())
        .first()
        .await?
        .unwrap();
    assert_ne!(fresh.id, offer.id);
    mail.assert_queued_times::<ApplicationApproved>(2);
    assert_eq!(
        Application::query()
            .find(submitted.id)
            .await?
            .unwrap()
            .decided_by_user_id,
        approved.decided_by_user_id
    );
    drop(queue);

    Ok(())
}

#[laravel::test]
async fn a_person_sees_only_the_applications_for_the_team_they_are_working_in(
    app: laravel::Application,
) -> laravel::Result<()> {
    let owner = user().await?;
    let first = team_for(&owner, "North Wind", "north-wind").await?;
    let other = user().await?;
    let second = team_for(&other, "South Wind", "south-wind").await?;
    let first_tenant = tenant_for(&first, "Quiet Brand", "quiet-brand").await?;
    let second_tenant = tenant_for(&second, "Secret Brand", "secret-brand").await?;
    application_for(
        &first,
        &first_tenant,
        "ada@x.test",
        "Visible Ada",
        ApplicationStatus::Submitted,
    )
    .await?;
    application_for(
        &second,
        &second_tenant,
        "secret@x.test",
        "Hidden Ada",
        ApplicationStatus::Submitted,
    )
    .await?;

    for index in 0..500 {
        create!(Tenant {
            team_id: first.id,
            name: format!("North {index}"),
            slug: format!("north-{index}"),
            tenant_type: TenantType::Member,
            domain: Some(format!("north-{index}.example")),
        })
        .await?;
        create!(Tenant {
            team_id: second.id,
            name: format!("South {index}"),
            slug: format!("south-{index}"),
            tenant_type: TenantType::Member,
            domain: Some(format!("south-{index}.example")),
        })
        .await?;
    }

    assert_eq!(Tenant::query().count().await?, 1002);
    app.get("/admin/applications")
        .acting_as(&owner)
        .with_session(session(first.id))
        .await
        .assert_ok()
        .assert_see("Visible Ada")
        .assert_dont_see("Hidden Ada")
        .assert_dont_see("Secret Brand");

    Ok(())
}

#[laravel::test]
async fn a_director_shelves_a_submitted_application_and_can_still_decide_it(
    app: laravel::Application,
) -> laravel::Result<()> {
    let owner = user().await?;
    let team = team_for(&owner, "North Wind", "north-wind").await?;
    let member = person(&owner, &team, app::models::InvitationRole::Member).await?;
    let intern = person(&owner, &team, app::models::InvitationRole::Intern).await?;
    let tenant = tenant_for(&team, "Quiet Brand", "quiet-brand").await?;
    let submitted = application_for(&team, &tenant, "ada@x.test", "Shelf Ada", ApplicationStatus::Submitted).await?;
    let started = application_for(
        &team,
        &tenant,
        "start@x.test",
        "Still Started",
        ApplicationStatus::Started,
    )
    .await?;
    let elsewhere_owner = user().await?;
    let elsewhere = team_for(&elsewhere_owner, "South Wind", "south-wind").await?;
    let secret = application_for(
        &elsewhere,
        &tenant_for(&elsewhere, "Secret Brand", "secret-brand").await?,
        "secret@x.test",
        "Secret Shelf",
        ApplicationStatus::Submitted,
    )
    .await?;
    let mail = mail::fake();

    app.post(format!("/admin/application-shelves/{}", submitted.id))
        .acting_as(&member)
        .with_session(session(team.id))
        .await
        .assert_forbidden();
    app.get("/admin/applications")
        .acting_as(&intern)
        .with_session(session(team.id))
        .await
        .assert_redirect_to("/account");
    app.post(format!("/admin/application-shelves/{}", secret.id))
        .acting_as(&owner)
        .with_session(session(team.id))
        .await
        .assert_not_found()
        .assert_dont_see("Secret Shelf");

    app.post(format!("/admin/application-shelves/{}", submitted.id))
        .acting_as(&owner)
        .with_session(session(team.id))
        .await
        .assert_redirect();
    let shelved = Application::query().find(submitted.id).await?.unwrap();
    assert_eq!(shelved.status, ApplicationStatus::Shelved);
    assert_eq!(shelved.decided_by_user_id, Some(i64::try_from(owner.id).unwrap()));
    app.post(format!("/admin/application-shelves/{}", started.id))
        .acting_as(&owner)
        .with_session(session(team.id))
        .await
        .assert_redirect();
    assert_eq!(
        Application::query().find(started.id).await?.unwrap().status,
        ApplicationStatus::Started
    );
    mail.assert_nothing_sent();

    app.post(format!("/admin/application-approvals/{}", submitted.id))
        .acting_as(&owner)
        .with_session(session(team.id))
        .await
        .assert_redirect();
    assert_eq!(
        Application::query().find(submitted.id).await?.unwrap().status,
        ApplicationStatus::Approved
    );

    Ok(())
}

#[laravel::test]
async fn a_director_declines_a_shelved_application_without_a_team_or_another_mail(
    app: laravel::Application,
) -> laravel::Result<()> {
    let owner = user().await?;
    let team = team_for(&owner, "North Wind", "north-wind").await?;
    let tenant = tenant_for(&team, "Quiet Brand", "quiet-brand").await?;
    let submitted = application_for(&team, &tenant, "ada@x.test", "Shelf Ada", ApplicationStatus::Submitted).await?;
    let teams = Team::query().count().await?;
    let mail = mail::fake();

    app.post(format!("/admin/application-shelves/{}", submitted.id))
        .acting_as(&owner)
        .with_session(session(team.id))
        .await
        .assert_redirect();
    app.post(format!("/admin/application-declines/{}", submitted.id))
        .acting_as(&owner)
        .with_session(session(team.id))
        .await
        .assert_redirect();

    let declined = Application::query().find(submitted.id).await?.unwrap();
    assert_eq!(declined.status, ApplicationStatus::Declined);
    assert_eq!(declined.decided_by_user_id, Some(i64::try_from(owner.id).unwrap()));
    assert!(declined.decided_at.is_some());
    assert_eq!(Team::query().count().await?, teams);
    mail.assert_nothing_sent();

    Ok(())
}
