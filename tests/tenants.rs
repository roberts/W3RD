#[path = "support.rs"]
mod support;

use app::actions::tenancy::{self, Memory, NewTenant};
use app::models::{InvitationRole, Team, TeamRoleName, TeamType, Tenant, User};
use app::support::tenancy::TenantType;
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

async fn person(owner: &User, team: &Team, role: InvitationRole) -> laravel::Result<User> {
    let person = user().await?;
    work_in(team.id);
    let invitation = tenancy::invite(owner, team, person.email.clone(), role).await?;
    tenancy::accept_invitation(&person, invitation.id, &Memory::new(None)).await?;
    Ok(person)
}

#[laravel::test]
async fn a_new_team_has_no_tenants_and_its_owner_cannot_add_one(app: Application) -> laravel::Result<()> {
    let owner = user().await?;
    let team = team_for(&owner, "North Wind", "north-wind").await?;

    assert_eq!(Tenant::query().filter(Tenant::team_id.eq(team.id)).count().await?, 0);
    let team_id = team.id.to_string();
    app.post("/tenant-approvals")
        .acting_as(&owner)
        .with_session(session(team.id))
        .form(fields(&[
            ("team_id", team_id.as_str()),
            ("name", "Brand"),
            ("slug", "brand"),
            ("tenant_type", "member"),
        ]))
        .await
        .assert_forbidden();

    Ok(())
}

#[laravel::test]
async fn an_admin_owner_approves_tenants_without_joining_that_team(app: Application) -> laravel::Result<()> {
    let operator = operator().await?;
    let owner = user().await?;
    let team = team_for(&owner, "North Wind", "north-wind").await?;
    let member = person(&owner, &team, InvitationRole::Member).await?;
    let intern = person(&owner, &team, InvitationRole::Intern).await?;

    let team_id = team.id.to_string();
    for (name, slug, domain) in [
        ("First Brand", "first-brand", "first.example"),
        ("Second Brand", "second-brand", "second.example"),
    ] {
        app.post("/tenant-approvals")
            .acting_as(&operator)
            .form(fields(&[
                ("team_id", team_id.as_str()),
                ("name", name),
                ("slug", slug),
                ("tenant_type", "member"),
                ("domain", domain),
            ]))
            .await
            .assert_redirect()
            .assert_session_has("status", format!("{name} added."));
    }

    assert!(tenancy::live_role(&operator, team.id).await?.is_none());

    for viewer in [&owner, &member, &intern] {
        app.get("/tenants")
            .acting_as(viewer)
            .with_session(session(team.id))
            .await
            .assert_ok()
            .assert_see("First Brand")
            .assert_see("first.example")
            .assert_see("Second Brand")
            .assert_see("second.example");
    }

    app.get("/memberships")
        .acting_as(&intern)
        .with_session(session(team.id))
        .await
        .assert_forbidden();

    Ok(())
}

#[laravel::test]
async fn a_bare_domain_is_one_hostname_and_may_stay_empty(app: Application) -> laravel::Result<()> {
    let operator = operator().await?;
    let owner = user().await?;
    let team = team_for(&owner, "North Wind", "north-wind").await?;

    let team_id = team.id.to_string();
    for domain in ["www.drewroberts.com", "https://drewroberts.com", "drewroberts.com/join"] {
        app.post("/tenant-approvals")
            .acting_as(&operator)
            .form(fields(&[
                ("team_id", team_id.as_str()),
                ("name", "Refused"),
                ("slug", "refused"),
                ("tenant_type", "member"),
                ("domain", domain),
            ]))
            .await
            .assert_invalid(&["domain"]);
    }

    app.post("/tenant-approvals")
        .acting_as(&operator)
        .form(fields(&[
            ("team_id", team_id.as_str()),
            ("name", "Open Brand"),
            ("slug", "open-brand"),
            ("tenant_type", "member"),
            ("domain", "drewroberts.com"),
        ]))
        .await
        .assert_redirect();
    app.post("/tenant-approvals")
        .acting_as(&operator)
        .form(fields(&[
            ("team_id", team_id.as_str()),
            ("name", "Same Host"),
            ("slug", "same-host"),
            ("tenant_type", "member"),
            ("domain", "drewroberts.com"),
        ]))
        .await
        .assert_invalid(&["domain"]);

    for (name, slug) in [("Quiet", "quiet"), ("Quieter", "quieter")] {
        app.post("/tenant-approvals")
            .acting_as(&operator)
            .form(fields(&[
                ("team_id", team_id.as_str()),
                ("name", name),
                ("slug", slug),
                ("tenant_type", "member"),
            ]))
            .await
            .assert_redirect();
    }

    assert_eq!(
        Tenant::query()
            .filter(Tenant::team_id.eq(team.id) & Tenant::domain.is_null())
            .count()
            .await?,
        2
    );

    Ok(())
}

#[laravel::test]
async fn another_team_cannot_see_a_tenant_name(app: Application) -> laravel::Result<()> {
    let operator = operator().await?;
    let owner = user().await?;
    let team = team_for(&owner, "North Wind", "north-wind").await?;
    let other = user().await?;
    let elsewhere = team_for(&other, "Elsewhere", "elsewhere").await?;
    work_in(0);
    laravel::context::add("on_crm", true);
    let tenant = tenancy::approve_tenant(
        &operator,
        NewTenant {
            team_id: team.id,
            name: "Secret Brand".to_owned(),
            slug: "secret-brand".to_owned(),
            tenant_type: TenantType::Member,
            domain: None,
            step_one_choices: None,
            step_two_choices: None,
        },
    )
    .await?;

    app.get(format!("/tenants/{}", tenant.id))
        .acting_as(&other)
        .with_session(session(elsewhere.id))
        .await
        .assert_not_found()
        .assert_dont_see("Secret Brand");

    Ok(())
}

#[laravel::test]
async fn member_and_founding_joins_follow_the_tenant_type(app: Application) -> laravel::Result<()> {
    let operator = operator().await?;
    let owner = user().await?;
    let team = team_for(&owner, "North Wind", "north-wind").await?;
    laravel::context::add("on_crm", true);
    let member_tenant = tenancy::approve_tenant(
        &operator,
        NewTenant {
            team_id: team.id,
            name: "Member Brand".to_owned(),
            slug: "member-brand".to_owned(),
            tenant_type: TenantType::Member,
            domain: Some("member.example".to_owned()),
            step_one_choices: None,
            step_two_choices: None,
        },
    )
    .await?;
    let founding_tenant = tenancy::approve_tenant(
        &operator,
        NewTenant {
            team_id: team.id,
            name: "Founding Brand".to_owned(),
            slug: "founding-brand".to_owned(),
            tenant_type: TenantType::Founding,
            domain: Some("founding.example".to_owned()),
            step_one_choices: None,
            step_two_choices: None,
        },
    )
    .await?;

    let applicant = user().await?;
    assert!(tenancy::finish_member_join(&applicant, &member_tenant, &Memory::new(None)).await?);
    assert_eq!(
        tenancy::live_role(&applicant, team.id).await?,
        Some(TeamRoleName::Member)
    );
    assert!(!tenancy::finish_member_join(&applicant, &founding_tenant, &Memory::new(None)).await?);

    let founder = user().await?;
    let home = team_for(&founder, "Already Home", "already-home").await?;
    let founded = tenancy::finish_founding_join(
        &founder,
        &founding_tenant,
        "Founded Wind".to_owned(),
        "founded-wind".to_owned(),
        &Memory::new(Some(home.id)),
    )
    .await?
    .unwrap();
    assert_eq!(founded.team_type, TeamType::Founded);
    assert_eq!(founded.source_tenant_id, Some(founding_tenant.id));
    assert_eq!(Tenant::query().filter(Tenant::team_id.eq(founded.id)).count().await?, 0);
    assert!(tenancy::live_role(&founder, team.id).await?.is_none());
    assert_eq!(
        tenancy::live_role(&founder, founded.id).await?,
        Some(TeamRoleName::Owner)
    );
    let source = Tenant::query().find(founding_tenant.id).await?.unwrap();
    assert_eq!(source.team_id, team.id);

    let again = tenancy::finish_founding_join(
        &founder,
        &founding_tenant,
        "Another Wind".to_owned(),
        "another-wind".to_owned(),
        &Memory::new(Some(home.id)),
    )
    .await?
    .unwrap();
    assert_eq!(again.id, founded.id);
    assert_eq!(
        Team::query()
            .filter(Team::founded_by_user_id.eq(i64::try_from(founder.id).unwrap()))
            .count()
            .await?,
        1
    );

    app.delete(format!("/tenants/{}", member_tenant.id))
        .acting_as(&owner)
        .with_session(session(team.id))
        .await
        .assert_redirect()
        .assert_session_has("status", "Tenant closed.");
    app.get("/tenants")
        .acting_as(&owner)
        .with_session(session(team.id))
        .await
        .assert_ok()
        .assert_dont_see("Member Brand")
        .assert_see("Founding Brand");

    Ok(())
}
