#[path = "support.rs"]
mod support;

use app::actions::tenancy::{self, Memory};
use app::models::InvitationRole;
use app::models::{Team, Tenant};
use app::support::tenancy::TenantType;
use laravel::model::{create, update};
use laravel::testing::prelude::*;

use support::{session, team_for, user, work_in};

#[laravel::test]
async fn an_owner_saves_the_address_without_changing_the_working_team(app: Application) -> laravel::Result<()> {
    let owner = user().await?;
    let team = team_for(&owner, "North Wind", "north-wind").await?;

    app.patch("/admin/team")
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

    app.get("/admin/team")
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

#[laravel::test]
async fn an_admin_host_selects_that_farm_and_a_tenant_domain_selects_none(app: Application) -> laravel::Result<()> {
    let owner = user().await?;
    let mut farm = team_for(&owner, "North Farm", "north-farm").await?;
    update!(farm {
        admin_host: Some("north.example".to_owned())
    })
    .await?;
    create!(Tenant {
        team_id: farm.id,
        name: "Public Brand".to_owned(),
        slug: "public-brand".to_owned(),
        tenant_type: TenantType::Member,
        domain: Some("public.example".to_owned()),
    })
    .await?;

    app.get("/admin")
        .acting_as(&owner)
        .header("host", "north.example")
        .await
        .assert_ok()
        .assert_see("North Farm");
    app.get("/teams")
        .acting_as(&owner)
        .header("host", "public.example")
        .with_session(session(farm.id))
        .await
        .assert_ok()
        .assert_dont_see("North Farm");

    update!(farm {
        address: Some("notes.example".to_owned())
    })
    .await?;
    app.get("/admin")
        .acting_as(&owner)
        .header("host", "unknown.example")
        .with_session(session(farm.id))
        .await
        .assert_not_found()
        .assert_dont_see("North Farm");
    app.get("/admin")
        .acting_as(&owner)
        .header("host", "notes.example")
        .with_session(session(farm.id))
        .await
        .assert_not_found()
        .assert_dont_see("North Farm");
    app.get("/teams")
        .acting_as(&owner)
        .header("host", "notes.example")
        .with_session(session(farm.id))
        .await
        .assert_ok()
        .assert_dont_see("North Farm");

    Ok(())
}
