#[path = "support.rs"]
mod support;

use app::actions::tenancy::{self, Memory};
use app::models::InvitationRole;
use app::models::TeamRoleName;
use laravel::testing::prelude::*;

use support::{session, team_for, user, work_in};

async fn add_person(
    owner: &app::models::User,
    team: &app::models::Team,
    role: InvitationRole,
) -> laravel::Result<app::models::User> {
    let person = user().await?;
    work_in(team.id);
    let invitation = tenancy::invite(owner, team, person.email.clone(), role).await?;
    tenancy::accept_invitation(&person, invitation.id, &Memory::new(None)).await?;
    Ok(person)
}

#[laravel::test]
async fn the_roster_shows_names_and_emails_for_the_working_team(app: Application) -> laravel::Result<()> {
    let owner = user().await?;
    let team = team_for(&owner, "North Wind", "north-wind").await?;
    let member = add_person(&owner, &team, InvitationRole::Member).await?;

    app.get("/admin/memberships")
        .acting_as(&owner)
        .with_session(session(team.id))
        .await
        .assert_ok()
        .assert_see(&owner.name)
        .assert_see(&owner.email)
        .assert_see(&member.name)
        .assert_see(&member.email);

    Ok(())
}

#[laravel::test]
async fn an_intern_cannot_open_the_roster_and_a_member_cannot_administer(app: Application) -> laravel::Result<()> {
    let owner = user().await?;
    let team = team_for(&owner, "North Wind", "north-wind").await?;
    let intern = add_person(&owner, &team, InvitationRole::Intern).await?;
    let member = add_person(&owner, &team, InvitationRole::Member).await?;

    app.get("/admin/memberships")
        .acting_as(&intern)
        .with_session(session(team.id))
        .await
        .assert_redirect_to("/account");

    app.post("/admin/invitations")
        .acting_as(&member)
        .with_session(session(team.id))
        .form([("email", "extra@example.com"), ("role_name", "intern")])
        .await
        .assert_forbidden()
        .assert_see("Only a director can invite.");

    app.delete(format!("/admin/memberships/{}", intern.id))
        .acting_as(&member)
        .with_session(session(team.id))
        .await
        .assert_forbidden();

    Ok(())
}

#[laravel::test]
async fn removal_ends_the_membership_and_the_next_view_is_refused(app: Application) -> laravel::Result<()> {
    let owner = user().await?;
    let team = team_for(&owner, "North Wind", "north-wind").await?;
    let member = add_person(&owner, &team, InvitationRole::Member).await?;

    app.delete(format!("/admin/memberships/{}", member.id))
        .acting_as(&owner)
        .with_session(session(team.id))
        .await
        .assert_redirect()
        .assert_session_has("status", "Membership ended.");

    assert!(tenancy::live_role(&member, team.id).await?.is_none());
    app.get(format!("/teams/{}", team.slug))
        .acting_as(&member)
        .with_session(session(team.id))
        .await
        .assert_not_found()
        .assert_dont_see("North Wind");
    assert_ne!(tenancy::live_role(&owner, team.id).await?, Some(TeamRoleName::Intern));

    Ok(())
}
