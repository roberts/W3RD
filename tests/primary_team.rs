#[path = "support.rs"]
mod support;

use app::actions::tenancy::{self, Memory};
use app::models::InvitationRole;
use app::models::{Team, TeamRoleName, User};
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

#[laravel::test]
async fn setup_marks_one_primary_team_owned_by_the_operator(_app: Application) -> laravel::Result<()> {
    let operator = operator().await?;
    let owner = user().await?;
    let ordinary = team_for(&owner, "Ordinary Wind", "ordinary-wind").await?;

    let primary = Team::query().filter(Team::is_primary.eq(true)).get().await?;
    assert_eq!(primary.len(), 1);
    assert_eq!(primary[0].name, "W3RD frens");
    assert_eq!(primary[0].slug, "w3rd-frens");
    assert!(!ordinary.is_primary);
    assert_eq!(
        tenancy::live_role(&operator, primary[0].id).await?,
        Some(TeamRoleName::Director)
    );
    assert!(tenancy::live_role(&operator, ordinary.id).await?.is_none());

    Ok(())
}

#[laravel::test]
async fn the_operator_pauses_and_resumes_another_team(app: Application) -> laravel::Result<()> {
    let operator = operator().await?;
    let owner = user().await?;
    let team = team_for(&owner, "Pausable Wind", "pausable-wind").await?;
    let member = user().await?;
    work_in(team.id);
    let invitation = tenancy::invite(&owner, &team, member.email.clone(), InvitationRole::Member).await?;
    tenancy::accept_invitation(&member, invitation.id, &Memory::new(None)).await?;

    app.post(format!("/admin/teams/{}/suspension", team.slug))
        .acting_as(&operator)
        .await
        .assert_redirect()
        .assert_session_has("status", "Team paused.");

    app.get("/teams")
        .acting_as(&owner)
        .with_session(session(team.id))
        .await
        .assert_ok()
        .assert_dont_see("Pausable Wind");

    app.get(format!("/admin/teams/{}", team.slug))
        .acting_as(&operator)
        .await
        .assert_ok()
        .assert_see("Pausable Wind")
        .assert_dont_see(&member.email);

    app.delete(format!("/admin/teams/{}/suspension", team.slug))
        .acting_as(&operator)
        .await
        .assert_redirect()
        .assert_session_has("status", "Team available.");

    let team = Team::query().find(team.id).await?.unwrap();
    assert!(team.suspended_at.is_none());
    assert!(team.deleted_at.is_none());
    app.get("/teams")
        .acting_as(&owner)
        .await
        .assert_ok()
        .assert_see("Pausable Wind");

    Ok(())
}

#[laravel::test]
async fn a_closed_team_stays_closed_and_the_primary_team_stays_available(app: Application) -> laravel::Result<()> {
    let operator = operator().await?;
    let owner = user().await?;
    let team = team_for(&owner, "Closing Wind", "closing-wind").await?;
    work_in(team.id);
    tenancy::close_team(&owner, team.clone()).await?;

    app.delete(format!("/admin/teams/{}/suspension", team.slug))
        .acting_as(&operator)
        .await
        .assert_redirect();
    let team = Team::query().find(team.id).await?.unwrap();
    assert!(team.deleted_at.is_some());

    let primary = Team::query().filter(Team::is_primary.eq(true)).first().await?.unwrap();
    app.post(format!("/admin/teams/{}/suspension", primary.slug))
        .acting_as(&operator)
        .await
        .assert_invalid(&["team"]);
    app.delete(format!("/teams/{}", primary.slug))
        .acting_as(&operator)
        .with_session(session(primary.id))
        .await
        .assert_forbidden()
        .assert_see("The primary team stays open.");

    Ok(())
}

#[laravel::test]
async fn someone_else_does_not_see_the_admin_records(app: Application) -> laravel::Result<()> {
    let _operator = operator().await?;
    let owner = user().await?;
    let team = team_for(&owner, "Private Wind", "private-wind").await?;

    app.get("/admin/teams")
        .acting_as(&owner)
        .with_session(session(team.id))
        .await
        .assert_not_found()
        .assert_dont_see("Team records")
        .assert_dont_see("W3RD frens");

    Ok(())
}
