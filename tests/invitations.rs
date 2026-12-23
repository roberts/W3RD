#[path = "support.rs"]
mod support;

use app::actions::tenancy::{self, Memory};
use app::mail::team_invitation::TeamInvitation;
use app::models::InvitationRole;
use app::models::{TeamRoleName, User};
use laravel::mail;
use laravel::testing::prelude::*;

use support::{session, team_for, user, work_in};

#[laravel::test]
async fn an_invitation_is_the_same_whether_the_email_has_an_account(app: Application) -> laravel::Result<()> {
    let owner = user().await?;
    let team = team_for(&owner, "North Wind", "north-wind").await?;
    let existing = User::factory().create().await?;
    let mail = mail::fake();
    work_in(team.id);

    let known = tenancy::invite(&owner, &team, existing.email.clone(), InvitationRole::Member).await?;
    let fresh = tenancy::invite(&owner, &team, "fresh@example.com".to_owned(), InvitationRole::Intern).await?;

    app.post("/admin/invitations")
        .acting_as(&owner)
        .with_session(session(team.id))
        .form([("email", "again@example.com"), ("role_name", "member")])
        .await
        .assert_redirect()
        .assert_session_has("status", "Invitation sent.");

    mail.assert_queued_where::<TeamInvitation>(|email| email.has_to(&existing.email));
    mail.assert_queued_where::<TeamInvitation>(|email| {
        email.has_to("fresh@example.com") && email.subject().contains("North Wind")
    });
    assert_eq!(known.email, existing.email.to_ascii_lowercase());
    assert_eq!(fresh.role_name, InvitationRole::Intern);

    Ok(())
}

#[laravel::test]
async fn accepting_adds_the_offered_role_and_keeps_the_working_team(app: Application) -> laravel::Result<()> {
    let owner = user().await?;
    let team = team_for(&owner, "North Wind", "north-wind").await?;
    let member = user().await?;
    let home = team_for(&member, "Home Wind", "home-wind").await?;
    work_in(team.id);
    let invitation = tenancy::invite(&owner, &team, member.email.clone(), InvitationRole::Member).await?;

    tenancy::accept_invitation(&member, invitation.id, &Memory::new(Some(home.id))).await?;

    assert_eq!(tenancy::live_role(&member, team.id).await?, Some(TeamRoleName::Member));
    app.get("/teams")
        .acting_as(&member)
        .with_session(session(home.id))
        .await
        .assert_ok()
        .assert_see("director · Home Wind")
        .assert_dont_see("director · North Wind");

    Ok(())
}

#[laravel::test]
async fn an_invitation_expires_after_seven_days(app: Application) -> laravel::Result<()> {
    let owner = user().await?;
    let team = team_for(&owner, "North Wind", "north-wind").await?;
    let member = user().await?;
    work_in(team.id);
    let invitation = tenancy::invite(&owner, &team, member.email.clone(), InvitationRole::Intern).await?;

    let _clock = app.travel(8.days());
    app.post(format!("/admin/invitation-acceptances/{}", invitation.id))
        .acting_as(&member)
        .await
        .assert_invalid(&["invitation"]);
    assert!(tenancy::live_role(&member, team.id).await?.is_none());

    Ok(())
}

#[laravel::test]
async fn a_revoked_or_duplicate_invitation_does_not_add_a_second_membership(app: Application) -> laravel::Result<()> {
    let owner = user().await?;
    let team = team_for(&owner, "North Wind", "north-wind").await?;
    work_in(team.id);
    let invitation = tenancy::invite(&owner, &team, "once@example.com".to_owned(), InvitationRole::Member).await?;
    let duplicate = tenancy::invite(&owner, &team, "once@example.com".to_owned(), InvitationRole::Intern).await;
    assert!(duplicate.is_err());

    app.delete(format!("/admin/invitations/{}", invitation.id))
        .acting_as(&owner)
        .with_session(session(team.id))
        .await
        .assert_redirect()
        .assert_session_has("status", "Invitation ended.");

    let member = user().await?;
    let pending = tenancy::invite(&owner, &team, member.email.clone(), InvitationRole::Member).await?;
    tenancy::accept_invitation(&member, pending.id, &Memory::new(None)).await?;
    work_in(team.id);
    let second = tenancy::invite(&owner, &team, member.email.clone(), InvitationRole::Intern).await?;
    tenancy::accept_invitation(&member, second.id, &Memory::new(None)).await?;

    assert_eq!(tenancy::live_role(&member, team.id).await?, Some(TeamRoleName::Member));

    Ok(())
}
