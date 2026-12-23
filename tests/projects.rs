#[path = "support.rs"]
mod support;

use app::actions::tenancy::{self, Memory};
use app::models::{
    Application, ApplicationForm, ApplicationStatus, InvitationRole, JoinOffer, Project, ProjectStatus, Team,
    TeamRecord, TeamRoleName, Tenant, User,
};
use app::support::tenancy::TenantType;
use laravel::mail;
use laravel::model::{create, update};
use laravel::testing::prelude::*;
use laravel::time::ToSpan;
use serde_json::json;

use support::{session, team_for, user, work_in};

const DOMAIN: &str = "project.example";
const ORIGIN: &str = "https://project.example";

fn fields(pairs: &[(&str, &str)]) -> Vec<(String, String)> {
    pairs
        .iter()
        .map(|(key, value)| ((*key).to_owned(), (*value).to_owned()))
        .collect()
}

fn input_value(html: &str, name: &str) -> String {
    let marker = format!("name=\"{name}\" value=\"");
    let start = html.find(&marker).unwrap_or_else(|| panic!("missing {name}\n{html}"));
    html[start + marker.len()..]
        .split('"')
        .next()
        .unwrap_or_default()
        .to_owned()
}

async fn add_role(actor: &User, team: &Team, role: InvitationRole) -> laravel::Result<User> {
    let person = user().await?;
    work_in(team.id);
    let invitation = tenancy::invite(actor, team, person.email.clone(), role).await?;
    tenancy::accept_invitation(&person, invitation.id, &Memory::new(None)).await?;
    Ok(person)
}

async fn make_director(actor: &User, team: &Team) -> laravel::Result<User> {
    let person = add_role(actor, team, InvitationRole::Member).await?;
    work_in(team.id);
    tenancy::change_role(actor, team, &person, TeamRoleName::Director).await?;
    Ok(person)
}

async fn tenant_for(team: &Team, name: &str, slug: &str, tenant_type: TenantType) -> laravel::Result<Tenant> {
    create!(Tenant {
        team_id: team.id,
        name: name.to_owned(),
        slug: slug.to_owned(),
        tenant_type: tenant_type,
        domain: Some(format!("{slug}.example")),
        github_repo: Some("drewroberts/website".to_owned()),
        priority: 10,
    })
    .await
}

async fn application_for(team: &Team, tenant: &Tenant, email: &str, name: &str) -> laravel::Result<Application> {
    create!(Application {
        team_id: team.id,
        tenant_id: tenant.id,
        email: email.to_owned(),
        applicant_name: name.to_owned(),
        specialty: Some("design".to_owned()),
        objective: Some("site".to_owned()),
        form: ApplicationForm::Niche,
        status: ApplicationStatus::Submitted,
        brief: Some("A stored brief".to_owned()),
        submitted_at: Some(laravel::now()),
    })
    .await
}

fn project_form(pairs: &[(&str, &str)]) -> Vec<(String, String)> {
    fields(pairs)
}

#[laravel::test]
async fn approving_a_project_tenant_creates_one_project_and_leaves_the_stored_type(
    app: laravel::Application,
) -> laravel::Result<()> {
    let owner = user().await?;
    let team = team_for(&owner, "North Wind", "north-wind").await?;
    let mut tenant = tenant_for(&team, "Quiet Project", "quiet-project", TenantType::Project).await?;
    let application = application_for(&team, &tenant, "ada@x.test", "Ada").await?;
    let users = User::query().count().await?;
    let teams = Team::query().count().await?;
    let mail = mail::fake();

    app.post(format!("/admin/application-approvals/{}", application.id))
        .acting_as(&owner)
        .with_session(session(team.id))
        .await
        .assert_redirect();

    let project = Project::query().first().await?.unwrap();
    assert_eq!(project.team_id, team.id);
    assert_eq!(project.project_type, "external");
    assert_eq!(project.name, "Ada");
    assert_eq!(project.slug, "ada");
    assert_eq!(project.contact_name, "Ada");
    assert_eq!(project.contact_email, "ada@x.test");
    assert_eq!(project.description, "A stored brief");
    assert!(project.github_repo.is_none());
    assert!(project.constitution.is_empty());
    assert!(project.mvp_requirements.is_empty());
    assert_eq!(project.tenant_id, Some(tenant.id));
    assert_eq!(project.application_id, Some(application.id));
    assert_eq!(project.opened_by_user_id, i64::try_from(owner.id).unwrap());
    assert_eq!(Project::query().count().await?, 1);
    let accepted = Application::query().find(application.id).await?.unwrap();
    assert_eq!(accepted.status, ApplicationStatus::Accepted);
    assert_eq!(accepted.tenant_type_at_approval, Some(TenantType::Project));
    assert_eq!(User::query().count().await?, users);
    assert_eq!(Team::query().count().await?, teams);
    assert_eq!(JoinOffer::query().count().await?, 0);
    mail.assert_nothing_sent();

    update!(tenant {
        tenant_type: TenantType::Member
    })
    .await?;
    assert_eq!(
        Application::query()
            .find(application.id)
            .await?
            .unwrap()
            .tenant_type_at_approval,
        Some(TenantType::Project)
    );

    Ok(())
}

#[laravel::test]
async fn member_and_founding_approval_still_send_a_join_and_create_no_project(
    app: laravel::Application,
) -> laravel::Result<()> {
    let owner = user().await?;
    let team = team_for(&owner, "North Wind", "north-wind").await?;
    let member_tenant = tenant_for(&team, "Member Brand", "member-brand", TenantType::Member).await?;
    let founding_tenant = tenant_for(&team, "Found Brand", "found-brand", TenantType::Founding).await?;
    let member_application = application_for(&team, &member_tenant, "ada@x.test", "Ada").await?;
    let founding_application = application_for(&team, &founding_tenant, "bea@x.test", "Bea").await?;
    let teams = Team::query().count().await?;

    app.post(format!("/admin/application-approvals/{}", member_application.id))
        .acting_as(&owner)
        .with_session(session(team.id))
        .await
        .assert_redirect();
    app.post(format!("/admin/application-approvals/{}", founding_application.id))
        .acting_as(&owner)
        .with_session(session(team.id))
        .await
        .assert_redirect();

    assert_eq!(
        Application::query().find(member_application.id).await?.unwrap().status,
        ApplicationStatus::Approved
    );
    assert_eq!(
        Application::query()
            .find(founding_application.id)
            .await?
            .unwrap()
            .status,
        ApplicationStatus::Approved
    );
    assert_eq!(JoinOffer::query().count().await?, 2);
    assert_eq!(Project::query().count().await?, 0);
    assert_eq!(Team::query().count().await?, teams);

    Ok(())
}

#[laravel::test]
async fn an_accepted_email_can_start_another_niche_application(app: laravel::Application) -> laravel::Result<()> {
    let owner = user().await?;
    let team = team_for(&owner, "North Wind", "north-wind").await?;
    let mut tenant = tenant_for(&team, "Quiet Project", "quiet-project", TenantType::Project).await?;
    update!(tenant {
        domain: Some(DOMAIN.to_owned()),
        step_one_choices: Some(json!([{"specialty": "design", "objectives": ["site"]}])),
    })
    .await?;
    let application = application_for(&team, &tenant, "ada@x.test", "Ada").await?;
    app.post(format!("/admin/application-approvals/{}", application.id))
        .acting_as(&owner)
        .with_session(session(team.id))
        .await
        .assert_redirect();

    let page = app
        .get(format!("/forms/{DOMAIN}/design"))
        .header("origin", ORIGIN)
        .await;
    page.assert_ok();
    app.travel(2.seconds());
    let html = page.text();
    app.post(format!("/forms/{DOMAIN}/design"))
        .header("origin", ORIGIN)
        .header("sec-fetch-site", "cross-site")
        .with_ip([203, 0, 113, 9])
        .form(fields(&[
            ("applicant_name", "Ada"),
            ("email", "ada@x.test"),
            ("objective", "site"),
            ("step", "1"),
            ("proof", &input_value(&html, "proof")),
            ("my_name", ""),
            ("valid_from", &input_value(&html, "valid_from")),
        ]))
        .await
        .assert_ok()
        .assert_dont_see("This application has already been submitted");
    assert_eq!(Application::query().count().await?, 2);
    assert_eq!(
        Application::query()
            .filter(Application::status.eq(ApplicationStatus::Started))
            .count()
            .await?,
        1
    );

    Ok(())
}

#[laravel::test]
async fn a_member_cannot_approve_and_the_first_director_decision_stands(
    app: laravel::Application,
) -> laravel::Result<()> {
    let owner = user().await?;
    let team = team_for(&owner, "North Wind", "north-wind").await?;
    let other = make_director(&owner, &team).await?;
    let member = add_role(&owner, &team, InvitationRole::Member).await?;
    let tenant = tenant_for(&team, "Quiet Project", "quiet-project", TenantType::Project).await?;
    let application = application_for(&team, &tenant, "ada@x.test", "Ada").await?;

    app.post(format!("/admin/application-approvals/{}", application.id))
        .acting_as(&member)
        .with_session(session(team.id))
        .await
        .assert_forbidden();
    assert_eq!(Project::query().count().await?, 0);

    app.post(format!("/admin/application-approvals/{}", application.id))
        .acting_as(&owner)
        .with_session(session(team.id))
        .await
        .assert_redirect();
    app.post(format!("/admin/application-approvals/{}", application.id))
        .acting_as(&other)
        .with_session(session(team.id))
        .await;
    assert_eq!(Project::query().count().await?, 1);
    assert_eq!(
        Application::query().find(application.id).await?.unwrap().status,
        ApplicationStatus::Accepted
    );

    Ok(())
}

#[laravel::test]
async fn a_taken_starting_short_name_still_opens_the_project(app: laravel::Application) -> laravel::Result<()> {
    let owner = user().await?;
    let team = team_for(&owner, "North Wind", "north-wind").await?;
    let tenant = tenant_for(&team, "Quiet Project", "quiet-project", TenantType::Project).await?;
    create!(Project {
        team_id: team.id,
        project_type: "external".to_owned(),
        name: "Existing".to_owned(),
        slug: "ada".to_owned(),
        status: ProjectStatus::Active,
        contact_name: "Existing".to_owned(),
        contact_email: "existing@x.test".to_owned(),
        description: String::new(),
        constitution: String::new(),
        mvp_requirements: String::new(),
        opened_at: laravel::now(),
        opened_by_user_id: i64::try_from(owner.id).unwrap(),
    })
    .await?;
    let application = application_for(&team, &tenant, "ada@x.test", "Ada").await?;

    app.post(format!("/admin/application-approvals/{}", application.id))
        .acting_as(&owner)
        .with_session(session(team.id))
        .await
        .assert_redirect();

    let created = Project::query()
        .filter(Project::application_id.eq(application.id))
        .first()
        .await?
        .unwrap();
    assert_eq!(created.slug, format!("ada-{}", created.id));
    assert_eq!(
        Application::query().find(application.id).await?.unwrap().status,
        ApplicationStatus::Accepted
    );
    assert_eq!(Project::query().filter(Project::slug.eq("ada")).count().await?, 1);

    Ok(())
}

#[laravel::test]
async fn a_director_opens_edits_pauses_delivers_and_closes_a_project(app: laravel::Application) -> laravel::Result<()> {
    let owner = user().await?;
    let team = team_for(&owner, "North Wind", "north-wind").await?;
    let tenant = tenant_for(&team, "Quiet Brand", "quiet-brand", TenantType::Member).await?;
    let _taken = create!(Project {
        team_id: team.id,
        project_type: "external".to_owned(),
        name: "Taken".to_owned(),
        slug: "taken-wind".to_owned(),
        status: ProjectStatus::Active,
        contact_name: "Taken".to_owned(),
        contact_email: "taken@x.test".to_owned(),
        description: String::new(),
        constitution: String::new(),
        mvp_requirements: String::new(),
        opened_at: laravel::now(),
        opened_by_user_id: i64::try_from(owner.id).unwrap(),
    })
    .await?;

    app.post("/admin/projects")
        .acting_as(&owner)
        .with_session(session(team.id))
        .form(project_form(&[
            ("name", "Harbor"),
            ("slug", "harbor"),
            ("contact_name", "Ada"),
            ("contact_email", "ada@x.test"),
            ("github_repo", "DrewRoberts/Website"),
            ("description", "The first cut"),
            ("constitution", "Be direct"),
            ("mvp_requirements", "One page"),
            ("tenant_id", &tenant.id.to_string()),
            ("status", "active"),
        ]))
        .await
        .assert_redirect();
    let project = Project::query()
        .filter(Project::slug.eq("harbor"))
        .first()
        .await?
        .unwrap();
    assert_eq!(project.github_repo.as_deref(), Some("drewroberts/website"));
    assert!(project.application_id.is_none());
    assert_eq!(project.tenant_id, Some(tenant.id));
    assert!(project.delivered_at.is_none());

    app.get(format!("/admin/projects/{}", project.id))
        .acting_as(&owner)
        .with_session(session(team.id))
        .await
        .assert_ok()
        .assert_see("drewroberts/website")
        .assert_see("Tenant repository")
        .assert_see("Project repository");
    app.get("/admin/projects")
        .acting_as(&owner)
        .with_session(session(team.id))
        .await
        .assert_ok()
        .assert_see("Harbor");

    app.patch(format!("/admin/projects/{}", project.id))
        .acting_as(&owner)
        .with_session(session(team.id))
        .form(project_form(&[
            ("name", "Harbor"),
            ("slug", "taken-wind"),
            ("contact_name", "Ada"),
            ("contact_email", "ada@x.test"),
        ]))
        .await
        .assert_invalid(&["slug"]);
    assert_eq!(Project::query().find(project.id).await?.unwrap().slug, "harbor");

    app.patch(format!("/admin/projects/{}", project.id))
        .acting_as(&owner)
        .with_session(session(team.id))
        .form(project_form(&[
            ("name", "Harbor"),
            ("slug", "harbor"),
            ("contact_name", "Ada"),
            ("contact_email", "ada@x.test"),
            ("github_repo", ""),
            ("description", "The first cut"),
            ("constitution", "Be kinder"),
            ("mvp_requirements", "One page"),
            ("status", "paused"),
        ]))
        .await
        .assert_redirect();
    let paused = Project::query().find(project.id).await?.unwrap();
    assert_eq!(paused.status, ProjectStatus::Paused);
    assert!(paused.delivered_at.is_none());
    assert!(paused.github_repo.is_none());
    assert_eq!(paused.constitution, "Be kinder");

    app.patch(format!("/admin/projects/{}", project.id))
        .acting_as(&owner)
        .with_session(session(team.id))
        .form(project_form(&[
            ("name", "Harbor"),
            ("slug", "harbor"),
            ("contact_name", "Ada"),
            ("contact_email", "ada@x.test"),
            ("status", "delivered"),
        ]))
        .await
        .assert_redirect();
    let delivered = Project::query().find(project.id).await?.unwrap();
    let delivered_at = delivered.delivered_at.unwrap();
    app.travel(2.seconds());
    app.patch(format!("/admin/projects/{}", project.id))
        .acting_as(&owner)
        .with_session(session(team.id))
        .form(project_form(&[
            ("name", "Harbor Delivered"),
            ("slug", "harbor"),
            ("contact_name", "Ada"),
            ("contact_email", "ada@x.test"),
            ("status", "delivered"),
        ]))
        .await
        .assert_redirect();
    let stayed = Project::query().find(project.id).await?.unwrap();
    assert_eq!(stayed.name, "Harbor Delivered");
    assert_eq!(stayed.delivered_at, Some(delivered_at));

    app.delete(format!("/admin/projects/{}", project.id))
        .acting_as(&owner)
        .with_session(session(team.id))
        .await
        .assert_redirect();
    assert!(Project::query().find(project.id).await?.unwrap().deleted_at.is_some());
    app.get("/admin/projects")
        .acting_as(&owner)
        .with_session(session(team.id))
        .await
        .assert_ok()
        .assert_dont_see("Harbor Delivered");

    Ok(())
}

#[laravel::test]
async fn a_member_can_read_a_project_and_another_team_cannot(app: laravel::Application) -> laravel::Result<()> {
    let owner = user().await?;
    let team = team_for(&owner, "North Wind", "north-wind").await?;
    let member = add_role(&owner, &team, InvitationRole::Member).await?;
    let intern = add_role(&owner, &team, InvitationRole::Intern).await?;
    let south_owner = user().await?;
    let elsewhere = team_for(&south_owner, "South Wind", "south-wind").await?;
    app.post("/admin/projects")
        .acting_as(&owner)
        .with_session(session(team.id))
        .form(project_form(&[
            ("name", "Harbor"),
            ("slug", "harbor"),
            ("contact_name", "Secret Contact"),
            ("contact_email", "secret@x.test"),
            ("github_repo", "secret/repo"),
            ("constitution", "Secret Constitution"),
            ("description", "Visible work"),
        ]))
        .await
        .assert_redirect();
    let project = Project::query()
        .filter(Project::slug.eq("harbor"))
        .first()
        .await?
        .unwrap();

    app.get(format!("/admin/projects/{}", project.id))
        .acting_as(&member)
        .with_session(session(team.id))
        .await
        .assert_ok()
        .assert_see("Harbor")
        .assert_dont_see("Edit project");
    app.patch(format!("/admin/projects/{}", project.id))
        .acting_as(&member)
        .with_session(session(team.id))
        .form(project_form(&[
            ("name", "Changed"),
            ("slug", "harbor"),
            ("contact_name", "Secret Contact"),
            ("contact_email", "secret@x.test"),
        ]))
        .await
        .assert_forbidden();
    app.get("/admin/projects")
        .acting_as(&intern)
        .with_session(session(team.id))
        .await
        .assert_redirect_to("/account");

    app.get(format!("/admin/projects/{}", project.id))
        .acting_as(&south_owner)
        .with_session(session(elsewhere.id))
        .await
        .assert_not_found()
        .assert_dont_see("Secret Contact")
        .assert_dont_see("Secret Constitution")
        .assert_dont_see("secret/repo");

    Ok(())
}

#[laravel::test]
async fn a_working_record_names_a_project_from_this_team(app: laravel::Application) -> laravel::Result<()> {
    let owner = user().await?;
    let team = team_for(&owner, "North Wind", "north-wind").await?;
    let elsewhere = team_for(&user().await?, "South Wind", "south-wind").await?;
    work_in(elsewhere.id);
    let other = create!(Project {
        team_id: elsewhere.id,
        project_type: "external".to_owned(),
        name: "Foreign".to_owned(),
        slug: "foreign".to_owned(),
        status: ProjectStatus::Active,
        contact_name: "Foreign".to_owned(),
        contact_email: "foreign@x.test".to_owned(),
        description: String::new(),
        constitution: String::new(),
        mvp_requirements: String::new(),
        opened_at: laravel::now(),
        opened_by_user_id: i64::try_from(owner.id).unwrap(),
    })
    .await?;
    app.post("/admin/projects")
        .acting_as(&owner)
        .with_session(session(team.id))
        .form(project_form(&[
            ("name", "Harbor"),
            ("slug", "harbor"),
            ("contact_name", "Ada"),
            ("contact_email", "ada@x.test"),
        ]))
        .await
        .assert_redirect();
    let project = Project::query()
        .filter(Project::team_id.eq(team.id))
        .first()
        .await?
        .unwrap();
    let project_id = project.id.to_string();
    let other_id = other.id.to_string();

    app.post("/admin/team-records")
        .acting_as(&owner)
        .with_session(session(team.id))
        .form(fields(&[
            ("title", "Working note"),
            ("body", "The body"),
            ("project_id", &project_id),
        ]))
        .await
        .assert_redirect();
    let record = TeamRecord::query().first().await?.unwrap();
    assert_eq!(record.team_id, team.id);
    assert_eq!(record.project_id, Some(project.id));
    assert_eq!(record.title, "Working note");

    app.patch(format!("/admin/team-records/{}", record.id))
        .acting_as(&owner)
        .with_session(session(team.id))
        .form(fields(&[
            ("title", "Working note"),
            ("body", "The body"),
            ("project_id", &other_id),
        ]))
        .await
        .assert_invalid(&["project_id"]);
    assert_eq!(
        TeamRecord::query().find(record.id).await?.unwrap().project_id,
        Some(project.id)
    );

    Ok(())
}
