#[path = "support.rs"]
mod support;

use app::actions::summaries;
use app::actions::tenancy::{self, Memory};
use app::mail::application_summary::ApplicationSummaryMail;
use app::models::{Application, ApplicationForm, ApplicationStatus, ApplicationSummary, InvitationRole, Team, Tenant};
use app::support::tenancy::TenantType;
use laravel::mail;
use laravel::model::{create, update};
use laravel::testing::prelude::*;
use laravel::time::ToSpan;

use support::{from_matches, session, team_for, user, work_in};

async fn submitted(team: &Team, name: &str) -> laravel::Result<Application> {
    let tenant = create!(Tenant {
        team_id: team.id,
        name: format!("{name} brand"),
        slug: name.to_ascii_lowercase().replace(' ', "-"),
        tenant_type: TenantType::Member,
        domain: Some(format!("{}.example", name.to_ascii_lowercase().replace(' ', "-"))),
        priority: 10,
    })
    .await?;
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
async fn the_summary_waits_until_1620_eastern_and_mails_each_open_teams_directors_once(
    app: laravel::Application,
) -> laravel::Result<()> {
    let owner = user().await?;
    let team = team_for(&owner, "North Wind", "north-wind").await?;
    work_in(team.id);
    let member = user().await?;
    let invitation = tenancy::invite(&owner, &team, member.email.clone(), InvitationRole::Member).await?;
    tenancy::accept_invitation(&member, invitation.id, &Memory::new(None)).await?;

    let farm_owner = user().await?;
    let mut farm = team_for(&farm_owner, "North Farm", "north-farm").await?;
    update!(farm {
        admin_host: Some("north.example".to_owned())
    })
    .await?;
    let child_owner = user().await?;
    let source = create!(Tenant {
        team_id: farm.id,
        name: "Farm Source".to_owned(),
        slug: "farm-source".to_owned(),
        tenant_type: TenantType::Founding,
        domain: None::<String>,
    })
    .await?;
    let mut child = team_for(&child_owner, "Child Wind", "child-wind").await?;
    update!(child {
        source_tenant_id: Some(source.id)
    })
    .await?;

    let paused_owner = user().await?;
    let mut paused = team_for(&paused_owner, "Paused Wind", "paused-wind").await?;
    update!(paused {
        suspended_at: laravel::now()
    })
    .await?;

    let day = laravel::now().in_tz("America/New_York")?.date();
    app.travel_to(day.at(16, 19, 0, 0).in_tz("America/New_York")?.timestamp());
    let window = submitted(&team, "Window Ada").await?;
    let mut older = submitted(&team, "Older Ada").await?;
    update!(older {
        submitted_at: Some(laravel::now().minus(3.days()))
    })
    .await?;
    let mut shelved = submitted(&team, "Shelved Ada").await?;
    update!(shelved {
        status: ApplicationStatus::Shelved
    })
    .await?;
    let farm_row = submitted(&farm, "Farm Ada").await?;
    let child_row = submitted(&child, "Child Ada").await?;
    let paused_row = submitted(&paused, "Paused Ada").await?;
    let mail = mail::fake();

    summaries::send_due().await?;
    mail.assert_not_sent::<ApplicationSummaryMail>();
    assert_eq!(ApplicationSummary::query().count().await?, 0);

    app.travel_to(day.at(16, 20, 0, 0).in_tz("America/New_York")?.timestamp());
    summaries::send_due().await?;

    let crm = laravel::config()
        .section::<app::config::tenancy::Tenancy>()
        .crm_host
        .clone();
    let crm_link = format!("https://{crm}/admin/applications/{}", window.id);
    let farm_link = format!("https://north.example/admin/applications/{}", farm_row.id);
    let child_link = format!("https://north.example/admin/applications/{}", child_row.id);
    let older_link = format!("/admin/applications/{}", older.id);
    let shelved_link = format!("/admin/applications/{}", shelved.id);
    let paused_link = format!("/admin/applications/{}", paused_row.id);
    let queued = mail.queued::<ApplicationSummaryMail>();
    assert_eq!(queued.len(), 3);
    assert!(
        queued
            .iter()
            .any(|email| email.has_to(&owner.email) && from_matches(email))
    );
    assert!(queued.iter().any(|email| email.has_to(&farm_owner.email)));
    assert!(queued.iter().any(|email| email.has_to(&child_owner.email)));
    assert!(
        queued
            .iter()
            .all(|email| !email.has_to(&member.email) && !email.has_to(&paused_owner.email))
    );
    let html = queued
        .iter()
        .map(|email| email.html().unwrap_or("").to_owned())
        .collect::<Vec<_>>()
        .join("\n");
    assert!(html.contains(&crm_link));
    assert!(html.contains(&farm_link));
    assert!(html.contains(&child_link));
    assert!(!html.contains(&older_link));
    assert!(!html.contains(&shelved_link));
    assert!(!html.contains(&paused_link));
    assert_eq!(ApplicationSummary::query().count().await?, 3);
    let today = laravel::now().in_tz("America/New_York")?.date();
    assert!(
        ApplicationSummary::query()
            .get()
            .await?
            .iter()
            .all(|row| row.sent_on == today)
    );

    summaries::send_due().await?;
    assert_eq!(mail.queued::<ApplicationSummaryMail>().len(), 3);
    assert_eq!(ApplicationSummary::query().count().await?, 3);

    app.get("/admin")
        .acting_as(&owner)
        .with_session(session(team.id))
        .await
        .assert_ok()
        .assert_see("Window Ada")
        .assert_see("Older Ada")
        .assert_see("Shelved Ada")
        .assert_dont_see("Paused Ada");

    Ok(())
}
