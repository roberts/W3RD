#[path = "support.rs"]
mod support;

use app::actions::tenancy::{self, Memory};
use app::models::InvitationRole;
use app::models::TeamRoleName;
use laravel::testing::prelude::*;

use support::{session, team_for, user, work_in};

#[laravel::test]
async fn one_open_team_is_selected_on_the_crm(app: Application) -> laravel::Result<()> {
    let owner = user().await?;
    let team = team_for(&owner, "Only Wind", "only-wind").await?;

    app.get("/teams")
        .acting_as(&owner)
        .await
        .assert_ok()
        .assert_see("Only Wind")
        .assert_session_has("current_team_id", team.id);

    Ok(())
}

#[laravel::test]
async fn switching_replaces_the_working_team_and_a_second_join_leaves_it(app: Application) -> laravel::Result<()> {
    let owner = user().await?;
    let first = team_for(&owner, "First Wind", "first-wind").await?;
    let second = tenancy::create_team(
        &owner,
        "Second Wind".to_owned(),
        "second-wind".to_owned(),
        &Memory::new(Some(first.id)),
    )
    .await?;

    app.get("/teams")
        .acting_as(&owner)
        .with_session(session(first.id))
        .await
        .assert_ok()
        .assert_see("director · First Wind")
        .assert_dont_see("director · Second Wind");

    app.get(format!("/teams/{}", second.slug))
        .acting_as(&owner)
        .with_session(session(first.id))
        .await
        .assert_not_found()
        .assert_see("director · First Wind")
        .assert_dont_see("open tenants");

    let second_id = second.id.to_string();
    let switched = app
        .patch("/admin/current-team")
        .acting_as(&owner)
        .with_session(session(first.id))
        .form([("team_id", second_id.as_str())])
        .await;
    switched
        .assert_redirect()
        .assert_session_has("current_team_id", second.id);

    app.get("/teams")
        .acting_as(&owner)
        .with_cookies_from(&switched)
        .await
        .assert_ok()
        .assert_see("director · Second Wind")
        .assert_dont_see("director · First Wind");

    let other = user().await?;
    let elsewhere = team_for(&other, "Elsewhere", "elsewhere").await?;
    work_in(elsewhere.id);
    let invitation = tenancy::invite(&other, &elsewhere, owner.email.clone(), InvitationRole::Member).await?;
    tenancy::accept_invitation(&owner, invitation.id, &Memory::new(Some(first.id))).await?;

    assert_eq!(
        tenancy::live_role(&owner, elsewhere.id).await?,
        Some(TeamRoleName::Member)
    );
    app.get("/teams")
        .acting_as(&owner)
        .with_session(session(first.id))
        .await
        .assert_ok()
        .assert_see("director · First Wind")
        .assert_dont_see("director · Elsewhere");

    Ok(())
}
