#[path = "support.rs"]
mod support;

use app::actions::tenancy::{self, Memory};
use app::models::InvitationRole;
use app::models::Team;
use laravel::testing::prelude::*;

use support::{session, team_for, user, work_in};

#[laravel::test]
async fn an_owner_saves_the_address_without_changing_the_working_team(app: Application) -> laravel::Result<()> {
    let owner = user().await?;
    let team = team_for(&owner, "North Wind", "north-wind").await?;

    app.patch(format!("/teams/{}", team.slug))
        .acting_as(&owner)
        .with_session(session(team.id))
        .form([
            ("name", "North Wind"),
            ("slug", "north-wind"),
            ("address", "Notes.Example"),
        ])
        .await
        .assert_redirect()
        .assert_session_has("current_team_id", team.id)
        .assert_session_has("status", "Team updated.");

    let team = Team::query().find(team.id).await?.unwrap();
    assert_eq!(team.address.as_deref(), Some("notes.example"));

    Ok(())
}

#[laravel::test]
async fn a_member_cannot_edit_the_address(app: Application) -> laravel::Result<()> {
    let owner = user().await?;
    let team = team_for(&owner, "North Wind", "north-wind").await?;
    let member = user().await?;
    work_in(team.id);
    let invitation = tenancy::invite(&owner, &team, member.email.clone(), InvitationRole::Member).await?;
    tenancy::accept_invitation(&member, invitation.id, &Memory::new(Some(team.id))).await?;

    app.get(format!("/teams/{}/edit", team.slug))
        .acting_as(&member)
        .with_session(session(team.id))
        .await
        .assert_not_found();

    let team = Team::query().find(team.id).await?.unwrap();
    assert!(team.address.is_none());

    Ok(())
}

#[laravel::test]
async fn a_non_crm_host_selects_no_team(app: Application) -> laravel::Result<()> {
    let owner = user().await?;
    let team = team_for(&owner, "Hidden Address", "hidden-address").await?;
    work_in(team.id);
    tenancy::update_address(&owner, team.clone(), "notes.example".to_owned()).await?;

    app.get("/teams")
        .acting_as(&owner)
        .header("host", "notes.example")
        .with_session(session(team.id))
        .await
        .assert_ok()
        .assert_see("Select a team before its information is shown.")
        .assert_dont_see("Hidden Address");

    Ok(())
}
