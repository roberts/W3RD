#[path = "support.rs"]
mod support;

use app::actions::tenancy::{self, Memory, NewTenant};
use app::models::{
    Application as NicheApplication, ApplicationForm, ApplicationStatus, InvitationRole, Team, TeamRoleName, TeamType,
    Tenant, User,
};
use app::support::tenancy::TenantType;
use laravel::model::create;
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
    app.post("/admin/tenant-approvals")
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
        app.post("/admin/tenant-approvals")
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

    for viewer in [&owner, &member] {
        app.get("/admin/tenants")
            .acting_as(viewer)
            .with_session(session(team.id))
            .await
            .assert_ok()
            .assert_see("First Brand")
            .assert_see("first.example")
            .assert_see("Second Brand")
            .assert_see("second.example");
    }

    app.get("/admin/tenants")
        .acting_as(&intern)
        .with_session(session(team.id))
        .await
        .assert_redirect_to("/account");
    app.get("/admin/memberships")
        .acting_as(&intern)
        .with_session(session(team.id))
        .await
        .assert_redirect_to("/account");

    Ok(())
}

#[laravel::test]
async fn a_bare_domain_is_one_hostname_and_may_stay_empty(app: Application) -> laravel::Result<()> {
    let operator = operator().await?;
    let owner = user().await?;
    let team = team_for(&owner, "North Wind", "north-wind").await?;

    let team_id = team.id.to_string();
    for domain in ["www.drewroberts.com", "https://drewroberts.com", "drewroberts.com/join"] {
        app.post("/admin/tenant-approvals")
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

    app.post("/admin/tenant-approvals")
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
    app.post("/admin/tenant-approvals")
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
        app.post("/admin/tenant-approvals")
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
            github_repo: None,
            step_one_choices: None,
            step_two_choices: None,
            priority: None,
        },
    )
    .await?;

    app.get(format!("/admin/tenants/{}", tenant.id))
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
            github_repo: None,
            step_one_choices: None,
            step_two_choices: None,
            priority: None,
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
            github_repo: None,
            step_one_choices: None,
            step_two_choices: None,
            priority: None,
        },
    )
    .await?;

    let applicant = user().await?;
    assert!(
        tenancy::finish_member_join(
            &applicant,
            &member_tenant,
            member_tenant.tenant_type,
            &Memory::new(None)
        )
        .await?
    );
    assert_eq!(
        tenancy::live_role(&applicant, team.id).await?,
        Some(TeamRoleName::Member)
    );
    assert!(
        !tenancy::finish_member_join(
            &applicant,
            &founding_tenant,
            founding_tenant.tenant_type,
            &Memory::new(None)
        )
        .await?
    );

    let founder = user().await?;
    let home = team_for(&founder, "Already Home", "already-home").await?;
    let founded = tenancy::finish_founding_join(
        &founder,
        &founding_tenant,
        founding_tenant.tenant_type,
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
        Some(TeamRoleName::Director)
    );
    let source = Tenant::query().find(founding_tenant.id).await?.unwrap();
    assert_eq!(source.team_id, team.id);

    let again = tenancy::finish_founding_join(
        &founder,
        &founding_tenant,
        founding_tenant.tenant_type,
        "Another Wind".to_owned(),
        "another-wind".to_owned(),
        &Memory::new(Some(home.id)),
    )
    .await?
    .unwrap();
    assert_eq!(again.id, founded.id);
    assert_eq!(
        Team::query()
            .filter(
                Team::chairman_id.eq(i64::try_from(founder.id).unwrap())
                    & Team::source_tenant_id.eq(founding_tenant.id),
            )
            .count()
            .await?,
        1
    );

    app.delete(format!("/admin/tenants/{}", member_tenant.id))
        .acting_as(&owner)
        .with_session(session(team.id))
        .await
        .assert_redirect()
        .assert_session_has("status", "Tenant closed.");
    app.get("/admin/tenants")
        .acting_as(&owner)
        .with_session(session(team.id))
        .await
        .assert_ok()
        .assert_dont_see("Member Brand")
        .assert_see("Founding Brand");

    Ok(())
}

#[laravel::test]
async fn the_owner_stores_choice_documents_and_other_people_cannot(app: Application) -> laravel::Result<()> {
    let operator = operator().await?;
    let owner = user().await?;
    let team = team_for(&owner, "North Wind", "north-wind").await?;
    let member = person(&owner, &team, InvitationRole::Member).await?;
    let intern = person(&owner, &team, InvitationRole::Intern).await?;
    work_in(0);
    laravel::context::add("on_crm", true);
    let tenant = tenancy::approve_tenant(
        &operator,
        NewTenant {
            team_id: team.id,
            name: "Quiet Brand".to_owned(),
            slug: "quiet-brand".to_owned(),
            tenant_type: TenantType::Member,
            domain: Some("quiet.example".to_owned()),
            github_repo: None,
            step_one_choices: None,
            step_two_choices: None,
            priority: None,
        },
    )
    .await?;
    let application = create!(NicheApplication {
        team_id: team.id,
        tenant_id: tenant.id,
        email: "ada@x.test".to_owned(),
        applicant_name: "Ada".to_owned(),
        specialty: Some("design".to_owned()),
        objective: Some("site".to_owned()),
        form: ApplicationForm::Niche,
        status: ApplicationStatus::Started,
    })
    .await?;

    let step_one = r#"[{"specialty":"design","objectives":["site","brand"]}]"#;
    let step_two = r#"[{"key":"timeline","label":"Timeline","choices":["soon","later"]},{"key":"stage","label":"Stage","choices":["idea"]},{"key":"budget","label":"Budget","choices":["small"]}]"#;
    app.patch(format!("/admin/tenants/{}", tenant.id))
        .acting_as(&owner)
        .with_session(session(team.id))
        .form(fields(&[
            ("name", "Quiet Brand"),
            ("slug", "quiet-brand"),
            ("tenant_type", "member"),
            ("domain", "drewroberts.com"),
            ("github_repo", "https://github.com/drewroberts/website"),
            ("step_one_choices", step_one),
            ("step_two_choices", step_two),
        ]))
        .await
        .assert_redirect();
    let stored = Tenant::query().find(tenant.id).await?.unwrap();
    assert_eq!(stored.domain.as_deref(), Some("drewroberts.com"));
    assert_eq!(stored.github_repo.as_deref(), Some("drewroberts/website"));
    assert_eq!(
        stored
            .step_one_choices
            .as_ref()
            .and_then(|value| value.as_array())
            .map(Vec::len),
        Some(1)
    );
    assert_eq!(
        stored
            .step_two_choices
            .as_ref()
            .and_then(|value| value.as_array())
            .map(Vec::len),
        Some(3)
    );

    app.patch(format!("/admin/tenants/{}", tenant.id))
        .acting_as(&owner)
        .with_session(session(team.id))
        .form(fields(&[
            ("name", "Quiet Brand"),
            ("slug", "quiet-brand"),
            ("tenant_type", "member"),
            ("domain", "drewroberts.com"),
            ("step_one_choices", step_one),
            (
                "step_two_choices",
                r#"[{"key":"audience","label":"Audience","choices":["one"]}]"#,
            ),
        ]))
        .await
        .assert_invalid(&["step_two_choices"]);
    let unchanged = Tenant::query().find(tenant.id).await?.unwrap();
    assert_eq!(unchanged.step_one_choices, stored.step_one_choices);
    assert_eq!(unchanged.step_two_choices, stored.step_two_choices);
    assert_eq!(unchanged.domain.as_deref(), Some("drewroberts.com"));

    for person in [&member, &operator] {
        let working = if person.id == operator.id {
            Team::query()
                .filter(Team::is_primary.eq(true))
                .first()
                .await?
                .unwrap()
                .id
        } else {
            team.id
        };
        app.patch(format!("/admin/tenants/{}", tenant.id))
            .acting_as(person)
            .with_session(session(working))
            .form(fields(&[
                ("name", "Taken Over"),
                ("slug", "taken-over"),
                ("tenant_type", "founding"),
                ("domain", "taken.example"),
                ("step_one_choices", r#"[{"specialty":"other","objectives":["no"]}]"#),
                ("step_two_choices", step_two),
            ]))
            .await
            .assert_not_found();
    }
    app.patch(format!("/admin/tenants/{}", tenant.id))
        .acting_as(&intern)
        .with_session(session(team.id))
        .form(fields(&[
            ("name", "Taken Over"),
            ("slug", "taken-over"),
            ("tenant_type", "founding"),
            ("domain", "taken.example"),
            ("step_one_choices", r#"[{"specialty":"other","objectives":["no"]}]"#),
            ("step_two_choices", step_two),
        ]))
        .await
        .assert_redirect_to("/account");
    let guarded = Tenant::query().find(tenant.id).await?.unwrap();
    assert_eq!(guarded.domain.as_deref(), Some("drewroberts.com"));
    assert_eq!(guarded.name, "Quiet Brand");
    assert_eq!(guarded.step_one_choices, stored.step_one_choices);

    let other = tenancy::approve_tenant(
        &operator,
        NewTenant {
            team_id: team.id,
            name: "Other Brand".to_owned(),
            slug: "other-brand".to_owned(),
            tenant_type: TenantType::Member,
            domain: Some("other.example".to_owned()),
            github_repo: None,
            step_one_choices: None,
            step_two_choices: None,
            priority: None,
        },
    )
    .await?;
    app.patch(format!("/admin/tenants/{}", other.id))
        .acting_as(&owner)
        .with_session(session(team.id))
        .form(fields(&[
            ("name", "Other Brand"),
            ("slug", "other-brand"),
            ("tenant_type", "member"),
            ("domain", "drewroberts.com"),
        ]))
        .await
        .assert_invalid(&["domain"]);
    assert_eq!(
        Tenant::query().find(other.id).await?.unwrap().domain.as_deref(),
        Some("other.example")
    );

    app.patch(format!("/admin/tenants/{}", tenant.id))
        .acting_as(&owner)
        .with_session(session(team.id))
        .form(fields(&[
            ("name", "Quiet Brand"),
            ("slug", "quiet-brand"),
            ("tenant_type", "member"),
            ("domain", ""),
            ("github_repo", "drewroberts/website"),
            ("step_one_choices", step_one),
            ("step_two_choices", step_two),
        ]))
        .await
        .assert_redirect();
    assert!(Tenant::query().find(tenant.id).await?.unwrap().domain.is_none());

    app.patch(format!("/admin/tenants/{}", tenant.id))
        .acting_as(&owner)
        .with_session(session(team.id))
        .form(fields(&[
            ("name", "Quiet Brand"),
            ("slug", "quiet-brand"),
            ("tenant_type", "member"),
            ("domain", "next.example"),
            ("github_repo", "drewroberts/website"),
            ("step_one_choices", step_one),
            ("step_two_choices", step_two),
        ]))
        .await
        .assert_redirect();
    assert_eq!(
        NicheApplication::query().find(application.id).await?.unwrap().tenant_id,
        tenant.id
    );
    assert_eq!(
        Tenant::query().find(tenant.id).await?.unwrap().domain.as_deref(),
        Some("next.example")
    );
    assert_eq!(
        Tenant::query().find(tenant.id).await?.unwrap().github_repo.as_deref(),
        Some("drewroberts/website")
    );

    Ok(())
}

#[laravel::test]
async fn only_a_director_of_w3rd_frens_can_edit_priority(app: Application) -> laravel::Result<()> {
    let operator = operator().await?;
    let owner = user().await?;
    let team = team_for(&owner, "North Wind", "north-wind").await?;
    let tenant = create!(Tenant {
        team_id: team.id,
        name: "Quiet Brand".to_owned(),
        slug: "quiet-brand".to_owned(),
        tenant_type: TenantType::Member,
        domain: Some("quiet.example".to_owned()),
        priority: 10,
    })
    .await?;

    app.get(format!("/admin/tenants/{}/edit", tenant.id))
        .acting_as(&owner)
        .with_session(session(team.id))
        .await
        .assert_ok()
        .assert_dont_see("Priority");
    app.patch(format!("/admin/tenants/{}", tenant.id))
        .acting_as(&owner)
        .with_session(session(team.id))
        .form(fields(&[
            ("name", "Quiet Brand"),
            ("slug", "quiet-brand"),
            ("tenant_type", "member"),
            ("domain", "quiet.example"),
            ("priority", "40"),
        ]))
        .await
        .assert_invalid(&["priority"]);
    assert_eq!(Tenant::query().find(tenant.id).await?.unwrap().priority, 10);

    let primary = tenancy::primary_team().await?.unwrap();
    work_in(primary.id);
    let invitation = tenancy::invite(&operator, &primary, owner.email.clone(), InvitationRole::Member).await?;
    tenancy::accept_invitation(&owner, invitation.id, &Memory::new(None)).await?;
    tenancy::change_role(&operator, &primary, &owner, TeamRoleName::Director).await?;

    app.get(format!("/admin/tenants/{}/edit", tenant.id))
        .acting_as(&owner)
        .with_session(session(team.id))
        .await
        .assert_ok()
        .assert_see("Priority");
    app.patch(format!("/admin/tenants/{}", tenant.id))
        .acting_as(&owner)
        .with_session(session(team.id))
        .form(fields(&[
            ("name", "Quiet Brand"),
            ("slug", "quiet-brand"),
            ("tenant_type", "member"),
            ("domain", "quiet.example"),
            ("priority", "40"),
        ]))
        .await
        .assert_redirect();
    assert_eq!(Tenant::query().find(tenant.id).await?.unwrap().priority, 40);

    Ok(())
}
