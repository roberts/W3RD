#[path = "support.rs"]
mod support;

use app::actions::tenancy;
use app::jobs::store_working_note::StoreWorkingNote;
use app::models::{Team, TeamRecord, Tenant};
use laravel::queue;
use laravel::testing::prelude::*;

use support::{session, team_for, user};

#[laravel::test]
async fn a_guest_is_sent_to_sign_in(app: Application) -> laravel::Result<()> {
    app.get("/teams").await.assert_redirect_to("/login");

    Ok(())
}

#[laravel::test]
async fn a_person_creates_an_ordinary_team_with_no_tenants(app: Application) -> laravel::Result<()> {
    let owner = user().await?;
    tenancy::ensure_catalog().await?;

    app.post("/teams")
        .acting_as(&owner)
        .form([("name", "North Wind"), ("slug", "north-wind")])
        .await
        .assert_redirect()
        .assert_session_has("status", "Team created.");

    let team = Team::query()
        .filter(Team::slug.eq("north-wind"))
        .first()
        .await?
        .unwrap();
    assert_eq!(team.name, "North Wind");
    assert!(!team.is_primary);
    assert_eq!(Tenant::query().filter(Tenant::team_id.eq(team.id)).count().await?, 0);

    app.get("/teams")
        .acting_as(&owner)
        .with_session(session(team.id))
        .await
        .assert_ok()
        .assert_see("North Wind")
        .assert_see("0 tenants");

    Ok(())
}

#[laravel::test]
async fn a_duplicate_short_name_is_refused_and_a_display_name_may_repeat(app: Application) -> laravel::Result<()> {
    let first = user().await?;
    let second = user().await?;
    team_for(&first, "North Wind", "north-wind").await?;

    app.post("/teams")
        .acting_as(&second)
        .form([("name", "Other Wind"), ("slug", "north-wind")])
        .await
        .assert_invalid(&["slug"]);

    app.post("/teams")
        .acting_as(&second)
        .form([("name", "North Wind"), ("slug", "south-wind")])
        .await
        .assert_redirect();

    assert_eq!(Team::query().filter(Team::name.eq("North Wind")).count().await?, 2);

    Ok(())
}

#[laravel::test]
async fn another_team_is_refused_without_confirming_it_exists(app: Application) -> laravel::Result<()> {
    let first = user().await?;
    let second = user().await?;
    let hidden = team_for(&first, "Hidden Ledger", "hidden-ledger").await?;
    let working = team_for(&second, "Working Ledger", "working-ledger").await?;

    app.get(format!("/teams/{}", hidden.slug))
        .acting_as(&second)
        .with_session(session(working.id))
        .await
        .assert_not_found()
        .assert_dont_see("Hidden Ledger");

    Ok(())
}

#[laravel::test]
async fn a_working_record_inherits_the_team_and_an_empty_scope_stores_nothing(app: Application) -> laravel::Result<()> {
    let owner = user().await?;
    let team = team_for(&owner, "North Wind", "north-wind").await?;
    let queue = queue::fake();

    app.post("/admin/team-records")
        .acting_as(&owner)
        .with_session(session(team.id))
        .form([("title", "Kept note")])
        .await
        .assert_redirect();

    queue.assert_pushed_where::<StoreWorkingNote>(|job| job.title == "Kept note");
    drop(queue);

    app.post("/admin/team-records")
        .acting_as(&owner)
        .with_session(session(team.id))
        .form([("title", "Stored note")])
        .await
        .assert_redirect();

    let stored = TeamRecord::query()
        .filter(TeamRecord::title.eq("Stored note"))
        .first()
        .await?
        .unwrap();
    assert_eq!(stored.team_id, team.id);

    let outsider = user().await?;
    app.post("/admin/team-records")
        .acting_as(&outsider)
        .form([("title", "Orphan note")])
        .await
        .assert_redirect();

    assert!(
        TeamRecord::query()
            .filter(TeamRecord::title.eq("Orphan note"))
            .first()
            .await?
            .is_none()
    );

    Ok(())
}
