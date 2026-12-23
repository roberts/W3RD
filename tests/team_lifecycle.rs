#[path = "support.rs"]
mod support;

use app::actions::tenancy::{self, Memory};
use app::models::InvitationRole;
use app::models::{Team, TeamRoleName};
use laravel::testing::prelude::*;

use support::{session, team_for, user, work_in};

async fn add(owner: &app::models::User, team: &Team, role: InvitationRole) -> laravel::Result<app::models::User> {
    let person = user().await?;
    work_in(team.id);
    let invitation = tenancy::invite(owner, team, person.email.clone(), role).await?;
    tenancy::accept_invitation(&person, invitation.id, &Memory::new(None)).await?;
    Ok(person)
}

#[laravel::test]
async fn a_member_can_leave_and_the_last_owner_cannot(app: Application) -> laravel::Result<()> {
    let owner = user().await?;
    let team = team_for(&owner, "North Wind", "north-wind").await?;
    let member = add(&owner, &team, InvitationRole::Member).await?;

    app.post("/admin/membership-departures")
        .acting_as(&member)
        .with_session(session(team.id))
        .await
        .assert_redirect()
        .assert_session_has("status", "You left the team.");
    assert!(tenancy::live_role(&member, team.id).await?.is_none());

    app.post("/admin/membership-departures")
        .acting_as(&owner)
        .with_session(session(team.id))
        .await
        .assert_invalid(&["member"]);
    assert_eq!(tenancy::live_role(&owner, team.id).await?, Some(TeamRoleName::Director));

    Ok(())
}

#[laravel::test]
async fn an_owner_can_be_demoted_only_while_another_owner_remains(app: Application) -> laravel::Result<()> {
    let owner = user().await?;
    let team = team_for(&owner, "North Wind", "north-wind").await?;
    let second = add(&owner, &team, InvitationRole::Member).await?;

    app.patch(format!("/admin/memberships/{}", owner.id))
        .acting_as(&owner)
        .with_session(session(team.id))
        .form([("role_name", "member")])
        .await
        .assert_invalid(&["role_name"]);

    app.patch(format!("/admin/memberships/{}", second.id))
        .acting_as(&owner)
        .with_session(session(team.id))
        .form([("role_name", "director")])
        .await
        .assert_redirect();
    app.patch(format!("/admin/memberships/{}", owner.id))
        .acting_as(&owner)
        .with_session(session(team.id))
        .form([("role_name", "member")])
        .await
        .assert_invalid(&["role_name"]);

    assert_eq!(tenancy::live_role(&owner, team.id).await?, Some(TeamRoleName::Director));
    assert_eq!(
        tenancy::live_role(&second, team.id).await?,
        Some(TeamRoleName::Director)
    );

    Ok(())
}

#[laravel::test]
async fn closing_keeps_history_for_the_owner_and_stops_everyone_else(app: Application) -> laravel::Result<()> {
    let owner = user().await?;
    let team = team_for(&owner, "Closing Wind", "closing-wind").await?;
    let member = add(&owner, &team, InvitationRole::Member).await?;
    work_in(team.id);
    let invitation = tenancy::invite(&owner, &team, "pending@example.com".to_owned(), InvitationRole::Intern).await?;

    app.delete(format!("/teams/{}", team.slug))
        .acting_as(&owner)
        .with_session(session(team.id))
        .await
        .assert_redirect()
        .assert_session_has("status", "Team closed.");

    let stored = Team::query().find(team.id).await?.unwrap();
    assert!(stored.deleted_at.is_some());
    app.get(format!("/teams/{}", team.slug))
        .acting_as(&owner)
        .with_session(session(team.id))
        .await
        .assert_ok()
        .assert_see("Closing Wind")
        .assert_see("Closed team")
        .assert_see(&member.email);

    app.get(format!("/teams/{}", team.slug))
        .acting_as(&member)
        .with_session(session(team.id))
        .await
        .assert_not_found()
        .assert_dont_see("Closing Wind");

    let guest = user().await?;
    app.post(format!("/admin/invitation-acceptances/{}", invitation.id))
        .acting_as(&guest)
        .await
        .assert_invalid(&["invitation"]);

    Ok(())
}

#[laravel::test]
async fn rename_keeps_the_same_team_and_its_memberships(app: Application) -> laravel::Result<()> {
    let owner = user().await?;
    let team = team_for(&owner, "North Wind", "north-wind").await?;
    let member = add(&owner, &team, InvitationRole::Member).await?;

    app.patch("/admin/team")
        .acting_as(&owner)
        .with_session(session(team.id))
        .form([("name", "Renamed Wind"), ("slug", "renamed-wind"), ("address", "")])
        .await
        .assert_redirect();

    let renamed = Team::query().find(team.id).await?.unwrap();
    assert_eq!(renamed.slug, "renamed-wind");
    assert_eq!(renamed.name, "Renamed Wind");
    assert_eq!(
        tenancy::live_role(&member, renamed.id).await?,
        Some(TeamRoleName::Member)
    );

    let other = user().await?;
    team_for(&other, "Taken", "taken-wind").await?;
    app.patch("/admin/team")
        .acting_as(&owner)
        .with_session(session(team.id))
        .form([("name", "Renamed Wind"), ("slug", "taken-wind"), ("address", "")])
        .await
        .assert_invalid(&["slug"]);

    Ok(())
}
