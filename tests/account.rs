#[path = "support.rs"]
mod support;

use app::actions::tenancy::{self, Memory};
use app::models::{InvitationRole, Team, TeamRoleName, User};
use laravel::model::update;
use laravel::testing::prelude::*;

use support::{session, team_for, user, work_in};

fn fields(pairs: &[(&str, &str)]) -> Vec<(String, String)> {
    pairs
        .iter()
        .map(|(key, value)| ((*key).to_owned(), (*value).to_owned()))
        .collect()
}

async fn operator() -> laravel::Result<User> {
    tenancy::ensure_setup().await?;
    Ok(User::query()
        .filter(User::email.eq("drew@drewroberts.com"))
        .first()
        .await?
        .unwrap())
}

async fn add_member(actor: &User, team: &Team, role: InvitationRole) -> laravel::Result<User> {
    let person = user().await?;
    work_in(team.id);
    let invitation = tenancy::invite(actor, team, person.email.clone(), role).await?;
    tenancy::accept_invitation(&person, invitation.id, &Memory::new(None)).await?;
    Ok(person)
}

async fn make_director(actor: &User, team: &Team) -> laravel::Result<User> {
    let person = add_member(actor, team, InvitationRole::Member).await?;
    work_in(team.id);
    tenancy::change_role(actor, team, &person, TeamRoleName::Director).await?;
    Ok(person)
}

#[laravel::test]
async fn the_account_page_saves_the_display_name_and_leaves_email_and_username(
    app: Application,
) -> laravel::Result<()> {
    let mut owner = user().await?;
    let email = owner.email.clone();
    update!(owner {
        username: Some("ada".to_owned())
    })
    .await?;
    let _team = team_for(&owner, "North Wind", "north-wind").await?;

    let page = app.get("/account").acting_as(&owner).await;
    page.assert_ok()
        .assert_see(&email)
        .assert_see("ada")
        .assert_dont_see_html("name=\"email\"")
        .assert_dont_see_html("name=\"username\"");

    app.patch("/account")
        .acting_as(&owner)
        .form([("name", "Ada Lovelace")])
        .await
        .assert_redirect()
        .assert_session_has("status", "Name saved.");

    let saved = User::query().find(owner.id).await?.unwrap();
    assert_eq!(saved.name, "Ada Lovelace");
    assert_eq!(saved.email, email);
    assert_eq!(saved.username.as_deref(), Some("ada"));

    Ok(())
}

#[laravel::test]
async fn the_crm_switcher_lists_the_pages_each_role_may_open(app: Application) -> laravel::Result<()> {
    let operator = operator().await?;
    let primary = tenancy::primary_team().await?.unwrap();
    let director = make_director(&operator, &primary).await?;
    let member = add_member(&operator, &primary, InvitationRole::Member).await?;

    app.get("/account")
        .acting_as(&director)
        .with_session(session(primary.id))
        .await
        .assert_ok()
        .assert_see("Admin")
        .assert_see("Applications")
        .assert_see("Tenants")
        .assert_see("Projects")
        .assert_see("Records")
        .assert_see("People")
        .assert_see("Account")
        .assert_see("Invitations")
        .assert_see("Settings")
        .assert_dont_see("Teams");

    app.get("/account")
        .acting_as(&member)
        .with_session(session(primary.id))
        .await
        .assert_ok()
        .assert_see("Admin")
        .assert_see("Applications")
        .assert_see("Account")
        .assert_dont_see("Invitations")
        .assert_dont_see("Settings")
        .assert_dont_see("Teams");

    app.get("/account")
        .acting_as(&operator)
        .with_session(session(primary.id))
        .await
        .assert_ok()
        .assert_see("Teams")
        .assert_see("Approve a tenant");

    Ok(())
}

#[laravel::test]
async fn the_superadmin_sees_every_open_team_and_a_farm_omits_the_other_farm(app: Application) -> laravel::Result<()> {
    let operator = operator().await?;
    let primary = tenancy::primary_team().await?.unwrap();
    let open = team_for(&operator, "Open Wind", "open-wind").await?;
    let mut paused = team_for(&user().await?, "Paused Wind", "paused-wind").await?;
    let mut closed = team_for(&user().await?, "Closed Wind", "closed-wind").await?;
    update!(paused {
        suspended_at: laravel::now()
    })
    .await?;
    update!(closed {
        deleted_at: laravel::now()
    })
    .await?;

    app.get("/account")
        .acting_as(&operator)
        .with_session(session(primary.id))
        .await
        .assert_ok()
        .assert_see("Open Wind")
        .assert_see("W3RD frens")
        .assert_dont_see("Paused Wind")
        .assert_dont_see("Closed Wind");
    let _ = open;

    let owner = user().await?;
    let mut north = team_for(&owner, "North Farm", "north-farm").await?;
    let mut south = team_for(&owner, "South Farm", "south-farm").await?;
    update!(north {
        admin_host: Some("north.example".to_owned())
    })
    .await?;
    update!(south {
        admin_host: Some("south.example".to_owned())
    })
    .await?;
    let child_owner = user().await?;
    let mut child = team_for(&child_owner, "North Child", "north-child").await?;
    let source = laravel::model::create!(app::models::Tenant {
        team_id: north.id,
        name: "North Source".to_owned(),
        slug: "north-source".to_owned(),
        tenant_type: app::support::tenancy::TenantType::Founding,
        domain: None::<String>,
    })
    .await?;
    update!(child {
        source_tenant_id: Some(source.id)
    })
    .await?;
    work_in(child.id);
    let invitation = tenancy::invite(&child_owner, &child, owner.email.clone(), InvitationRole::Member).await?;
    tenancy::accept_invitation(&owner, invitation.id, &Memory::new(None)).await?;
    tenancy::change_role(&child_owner, &child, &owner, TeamRoleName::Director).await?;

    app.get("/account")
        .acting_as(&owner)
        .header("host", "north.example")
        .with_session(session(north.id))
        .await
        .assert_ok()
        .assert_see("North Farm")
        .assert_see("North Child")
        .assert_dont_see("South Farm")
        .assert_dont_see("Approve a tenant");

    Ok(())
}

#[laravel::test]
async fn an_intern_on_an_open_farm_sees_apply_and_not_the_admin_lists(app: Application) -> laravel::Result<()> {
    let owner = user().await?;
    let mut farm = team_for(&owner, "North Farm", "north-farm").await?;
    update!(farm {
        admin_host: Some("north.example".to_owned()),
        enrollment: app::models::Enrollment::Open,
    })
    .await?;
    let intern = add_member(&owner, &farm, InvitationRole::Intern).await?;

    app.get("/account")
        .acting_as(&intern)
        .header("host", "north.example")
        .with_session(session(farm.id))
        .await
        .assert_ok()
        .assert_see("Apply")
        .assert_dont_see("Applications")
        .assert_dont_see("Projects")
        .assert_dont_see("Invitations");

    Ok(())
}

#[laravel::test]
async fn only_the_chairman_moves_the_chair_and_the_cmo_must_already_belong(app: Application) -> laravel::Result<()> {
    let owner = user().await?;
    let team = team_for(&owner, "North Wind", "north-wind").await?;
    let other = make_director(&owner, &team).await?;
    let member = add_member(&owner, &team, InvitationRole::Member).await?;
    let intern = add_member(&owner, &team, InvitationRole::Intern).await?;
    let outsider = user().await?;
    let other_id = i64::try_from(other.id).unwrap().to_string();
    let member_id = i64::try_from(member.id).unwrap().to_string();
    let intern_id = i64::try_from(intern.id).unwrap().to_string();
    let outsider_id = i64::try_from(outsider.id).unwrap().to_string();

    app.patch("/admin/team")
        .acting_as(&other)
        .with_session(session(team.id))
        .form(fields(&[
            ("name", "North Wind"),
            ("slug", "north-wind"),
            ("chairman_id", &other_id),
        ]))
        .await
        .assert_invalid(&["chairman_id"]);
    assert_eq!(
        Team::query().find(team.id).await?.unwrap().chairman_id,
        i64::try_from(owner.id).unwrap()
    );

    app.patch("/admin/team")
        .acting_as(&owner)
        .with_session(session(team.id))
        .form(fields(&[
            ("name", "North Wind"),
            ("slug", "north-wind"),
            ("cmo_id", &intern_id),
        ]))
        .await
        .assert_invalid(&["cmo_id"]);
    app.patch("/admin/team")
        .acting_as(&owner)
        .with_session(session(team.id))
        .form(fields(&[
            ("name", "North Wind"),
            ("slug", "north-wind"),
            ("cmo_id", &outsider_id),
        ]))
        .await
        .assert_invalid(&["cmo_id"]);

    app.patch("/admin/team")
        .acting_as(&owner)
        .with_session(session(team.id))
        .form(fields(&[
            ("name", "North Wind"),
            ("slug", "north-wind"),
            ("cmo_id", &member_id),
        ]))
        .await
        .assert_redirect();
    assert_eq!(
        Team::query().find(team.id).await?.unwrap().cmo_id,
        Some(i64::try_from(member.id).unwrap())
    );

    app.patch("/admin/team")
        .acting_as(&owner)
        .with_session(session(team.id))
        .form(fields(&[
            ("name", "North Wind"),
            ("slug", "north-wind"),
            ("cmo_id", ""),
        ]))
        .await
        .assert_redirect();
    assert!(Team::query().find(team.id).await?.unwrap().cmo_id.is_none());

    app.patch("/admin/team")
        .acting_as(&owner)
        .with_session(session(team.id))
        .form(fields(&[
            ("name", "North Wind"),
            ("slug", "north-wind"),
            ("chairman_id", &other_id),
        ]))
        .await
        .assert_redirect();
    assert_eq!(
        Team::query().find(team.id).await?.unwrap().chairman_id,
        i64::try_from(other.id).unwrap()
    );

    Ok(())
}
