#[path = "support.rs"]
mod support;

use app::actions::tenancy;
use app::mail::application_received::ApplicationReceived;
use app::models::{Application, ApplicationStatus, Team, Tenant, User};
use app::support::tenancy::TenantType;
use laravel::mail;
use laravel::model::{create, update};
use laravel::testing::prelude::*;
use laravel::time::ToSpan;
use serde_json::json;

use support::{from_matches, team_for, user, work_in};

const DOMAIN: &str = "drewroberts.com";
const ORIGIN: &str = "https://drewroberts.com";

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

async fn operator() -> laravel::Result<User> {
    tenancy::ensure_setup().await?;
    Ok(User::query()
        .filter(User::email.eq("drew@drewroberts.com"))
        .first()
        .await?
        .unwrap())
}

async fn accepting_tenant(team: &Team, domain: &str, slug: &str) -> laravel::Result<Tenant> {
    create!(Tenant {
        team_id: team.id,
        name: "Quiet Brand".to_owned(),
        slug: slug.to_owned(),
        tenant_type: TenantType::Member,
        domain: Some(domain.to_owned()),
        step_one_choices: Some(json!([
            {"specialty": "design", "objectives": ["site", "brand"]},
            {"specialty": "build", "objectives": ["app"]}
        ])),
        step_two_choices: Some(json!([
            {"key": "timeline", "label": "Timeline", "choices": ["soon", "later"]},
            {"key": "stage", "label": "Stage", "choices": ["idea", "live"]},
            {"key": "budget", "label": "Budget", "choices": ["small", "large"]}
        ])),
    })
    .await
}

fn form_request(app: &laravel::Application, path: &str) -> laravel::testing::TestRequest {
    app.get(path).header("origin", ORIGIN)
}

async fn proof_and_token(app: &laravel::Application) -> laravel::Result<(String, String)> {
    let page = form_request(app, &format!("/forms/{DOMAIN}/design")).await;
    app.travel(2.seconds());
    let html = page.text();
    Ok((input_value(&html, "proof"), input_value(&html, "valid_from")))
}

fn post_form(app: &laravel::Application, path: &str, body: Vec<(String, String)>) -> laravel::testing::TestRequest {
    app.post(path)
        .header("origin", ORIGIN)
        .header("sec-fetch-site", "cross-site")
        .with_ip([203, 0, 113, 7])
        .form(body)
}

fn step_one(proof: &str, token: &str, name: &str, email: &str, objective: &str) -> Vec<(String, String)> {
    fields(&[
        ("applicant_name", name),
        ("email", email),
        ("objective", objective),
        ("step", "1"),
        ("proof", proof),
        ("my_name", ""),
        ("valid_from", token),
    ])
}

#[laravel::test]
async fn a_listed_specialty_starts_and_then_submits_one_niche_application(
    app: laravel::Application,
) -> laravel::Result<()> {
    let owner = user().await?;
    let team = team_for(&owner, "North Wind", "north-wind").await?;
    accepting_tenant(&team, DOMAIN, "quiet-brand").await?;
    let mail = mail::fake();
    let page = form_request(&app, &format!("/forms/{DOMAIN}/design")).await;
    page.assert_ok()
        .assert_header_contains("content-type", "text/html")
        .assert_header("access-control-allow-origin", ORIGIN)
        .assert_header_missing("access-control-allow-credentials")
        .assert_see("site")
        .assert_see("brand")
        .assert_see("design")
        .assert_see(&format!("{DOMAIN}/design"))
        .assert_see("name=\"proof\"")
        .assert_see("name=\"my_name\"")
        .assert_see("name=\"valid_from\"")
        .assert_dont_see("North Wind")
        .assert_dont_see("Quiet Brand");
    assert!(page.header("set-cookie").is_none());

    app.travel(2.seconds());
    let html = page.text();
    let proof = input_value(&html, "proof");
    let token = input_value(&html, "valid_from");
    let started = post_form(
        &app,
        &format!("/forms/{DOMAIN}/design"),
        step_one(&proof, &token, "OnlyStored", "ada@x.test", "site"),
    )
    .await;
    started
        .assert_ok()
        .assert_see("OnlyStored")
        .assert_see("ada@x.test")
        .assert_see("site")
        .assert_see("Timeline");
    assert!(started.header("set-cookie").is_none());

    let row = Application::query().first().await?.unwrap();
    assert_eq!(row.status, ApplicationStatus::Started);
    assert_eq!(row.form.as_str(), "niche");
    assert_eq!(row.team_id, team.id);
    assert!(row.x_username.is_none());
    assert!(row.github_username.is_none());
    assert!(row.step_two_answers.is_none());
    assert!(row.brief.is_none());

    let revised = post_form(
        &app,
        &format!("/forms/{DOMAIN}/design"),
        step_one(&proof, &token, "Ada Lovelace", "ada@x.test", "brand"),
    )
    .await;
    revised.assert_ok().assert_see("Ada Lovelace");
    let row = Application::query().find(row.id).await?.unwrap();
    assert_eq!(row.applicant_name, "Ada Lovelace");
    assert_eq!(row.objective.as_deref(), Some("brand"));
    assert_eq!(row.specialty.as_deref(), Some("design"));
    assert_eq!(Application::query().count().await?, 1);

    let submitted = post_form(
        &app,
        &format!("/forms/{DOMAIN}/design"),
        fields(&[
            ("email", "ada@x.test"),
            ("objective", "brand"),
            ("step", "2"),
            ("proof", &proof),
            ("timeline", "soon"),
            ("stage", "idea"),
            ("budget", "small"),
            ("brief", "A short brief"),
            ("campaign", r#"{"source":"niche"}"#),
            ("my_name", ""),
            ("valid_from", &token),
        ]),
    )
    .await;
    submitted
        .assert_ok()
        .assert_see("A short brief")
        .assert_see("soon")
        .assert_dont_see("Ada Lovelace");
    let row = Application::query().find(row.id).await?.unwrap();
    assert_eq!(row.status, ApplicationStatus::Submitted);
    assert_eq!(row.brief.as_deref(), Some("A short brief"));
    assert_eq!(row.applicant_name, "Ada Lovelace");
    assert_eq!(row.campaign, Some(json!({"source": "niche"})));
    let answers = row.step_two_answers.unwrap();
    assert_eq!(answers[0]["key"], "timeline");
    assert_eq!(answers[0]["label"], "Timeline");
    assert_eq!(answers[0]["value"], "soon");
    assert_eq!(answers[2]["key"], "budget");
    mail.assert_queued_where::<ApplicationReceived>(|email| {
        email.has_to("ada@x.test")
            && from_matches(email)
            && email
                .html()
                .unwrap_or("")
                .contains("We received your application to Quiet Brand. It is in review.")
    });

    Ok(())
}

#[laravel::test]
async fn a_submitted_or_waiting_email_stores_nothing_until_it_is_closed(
    app: laravel::Application,
) -> laravel::Result<()> {
    let owner = user().await?;
    let team = team_for(&owner, "North Wind", "north-wind").await?;
    let tenant = accepting_tenant(&team, DOMAIN, "quiet-brand").await?;
    let (proof, token) = proof_and_token(&app).await?;
    post_form(
        &app,
        &format!("/forms/{DOMAIN}/design"),
        step_one(&proof, &token, "Ada", "ada@x.test", "site"),
    )
    .await
    .assert_ok();
    post_form(
        &app,
        &format!("/forms/{DOMAIN}/design"),
        fields(&[
            ("email", "ada@x.test"),
            ("step", "2"),
            ("proof", &proof),
            ("timeline", "soon"),
            ("stage", "idea"),
            ("budget", "small"),
            ("brief", "Kept brief"),
            ("my_name", ""),
            ("valid_from", &token),
        ]),
    )
    .await
    .assert_ok();

    let again = post_form(
        &app,
        &format!("/forms/{DOMAIN}/design"),
        step_one(&proof, &token, "Changed", "ada@x.test", "brand"),
    )
    .await;
    again
        .assert_ok()
        .assert_see("This application has already been submitted and is in the approval process.")
        .assert_dont_see("name=\"applicant_name\"")
        .assert_dont_see("North Wind")
        .assert_dont_see("Quiet Brand");
    let row = Application::query().first().await?.unwrap();
    assert_eq!(row.brief.as_deref(), Some("Kept brief"));
    assert_eq!(row.applicant_name, "Ada");
    assert_eq!(row.status, ApplicationStatus::Submitted);

    let mut waiting = row;
    update!(waiting {
        status: ApplicationStatus::Approved
    })
    .await?;
    post_form(
        &app,
        &format!("/forms/{DOMAIN}/design"),
        step_one(&proof, &token, "Changed", "ada@x.test", "site"),
    )
    .await
    .assert_ok()
    .assert_see("A join message was already sent.")
    .assert_dont_see("name=\"applicant_name\"");
    assert_eq!(Application::query().count().await?, 1);

    let mut closed = Application::query().first().await?.unwrap();
    update!(closed {
        status: ApplicationStatus::Joined
    })
    .await?;
    post_form(
        &app,
        &format!("/forms/{DOMAIN}/design"),
        step_one(&proof, &token, "Next", "ada@x.test", "site"),
    )
    .await
    .assert_ok();
    assert_eq!(
        Application::query()
            .filter(Application::status.eq(ApplicationStatus::Started))
            .count()
            .await?,
        1
    );

    let declined = create!(Application {
        team_id: team.id,
        tenant_id: tenant.id,
        email: "bea@x.test".to_owned(),
        applicant_name: "Bea".to_owned(),
        specialty: Some("design".to_owned()),
        objective: Some("site".to_owned()),
        form: app::models::ApplicationForm::Niche,
        status: ApplicationStatus::Declined,
    })
    .await?;
    let _ = declined;
    post_form(
        &app,
        &format!("/forms/{DOMAIN}/design"),
        step_one(&proof, &token, "Bea Again", "bea@x.test", "site"),
    )
    .await
    .assert_ok();
    assert_eq!(
        Application::query()
            .filter(Application::email.eq("bea@x.test") & Application::status.eq(ApplicationStatus::Started))
            .count()
            .await?,
        1
    );

    post_form(
        &app,
        &format!("/forms/{DOMAIN}/design"),
        step_one(&proof, &token, "Ada Case", "Ada@x.test", "site"),
    )
    .await
    .assert_ok();
    assert_eq!(
        Application::query()
            .filter(Application::email.eq("Ada@x.test"))
            .count()
            .await?,
        1
    );
    assert!(
        Application::query()
            .filter(Application::email.eq("ada@x.test") & Application::status.eq(ApplicationStatus::Started))
            .first()
            .await?
            .is_some()
    );

    Ok(())
}

#[laravel::test]
async fn the_same_email_keeps_a_separate_open_application_on_each_tenant(
    app: laravel::Application,
) -> laravel::Result<()> {
    let owner = user().await?;
    let team = team_for(&owner, "North Wind", "north-wind").await?;
    let other_owner = user().await?;
    let other_team = team_for(&other_owner, "South Wind", "south-wind").await?;
    let first = accepting_tenant(&team, DOMAIN, "quiet-brand").await?;
    let second = accepting_tenant(&team, "second.example", "second-brand").await?;
    let third = accepting_tenant(&other_team, "third.example", "third-brand").await?;
    let (proof, token) = proof_and_token(&app).await?;
    post_form(
        &app,
        &format!("/forms/{DOMAIN}/design"),
        step_one(&proof, &token, "Ada", "ada@x.test", "site"),
    )
    .await
    .assert_ok();

    let second_page = app
        .get("/forms/second.example/design")
        .header("origin", "https://second.example")
        .await;
    app.travel(2.seconds());
    let second_html = second_page.text();
    post_form(
        &app,
        "/forms/second.example/design",
        step_one(
            &input_value(&second_html, "proof"),
            &input_value(&second_html, "valid_from"),
            "Ada",
            "ada@x.test",
            "site",
        ),
    )
    .header("origin", "https://second.example")
    .await
    .assert_ok();

    let third_page = app
        .get("/forms/third.example/design")
        .header("origin", "https://third.example")
        .await;
    app.travel(2.seconds());
    let third_html = third_page.text();
    app.post("/forms/third.example/design")
        .header("origin", "https://third.example")
        .with_ip([203, 0, 113, 7])
        .form(step_one(
            &input_value(&third_html, "proof"),
            &input_value(&third_html, "valid_from"),
            "Ada",
            "ada@x.test",
            "site",
        ))
        .await
        .assert_ok();

    let rows = Application::query()
        .filter(Application::email.eq("ada@x.test"))
        .get()
        .await?;
    assert_eq!(rows.len(), 3);
    assert_eq!(
        rows.iter().find(|row| row.tenant_id == first.id).unwrap().team_id,
        team.id
    );
    assert_eq!(
        rows.iter().find(|row| row.tenant_id == second.id).unwrap().team_id,
        team.id
    );
    assert_eq!(
        rows.iter().find(|row| row.tenant_id == third.id).unwrap().team_id,
        other_team.id
    );
    assert_eq!(
        Application::query().find(rows[0].id).await?.unwrap().status,
        ApplicationStatus::Started
    );

    Ok(())
}

#[laravel::test]
async fn public_refusals_stay_generic_and_store_nothing(app: laravel::Application) -> laravel::Result<()> {
    let owner = user().await?;
    let team = team_for(&owner, "North Wind", "north-wind").await?;
    let tenant = accepting_tenant(&team, DOMAIN, "quiet-brand").await?;
    create!(Application {
        team_id: team.id,
        tenant_id: tenant.id,
        email: "ada@x.test".to_owned(),
        applicant_name: "Ada".to_owned(),
        specialty: Some("design".to_owned()),
        objective: Some("site".to_owned()),
        form: app::models::ApplicationForm::Niche,
        status: ApplicationStatus::Submitted,
    })
    .await?;
    let (proof, token) = proof_and_token(&app).await?;

    let unavailable = "This form is unavailable.";
    let period = "Applications for this period have ended. Check back later.";
    app.get(format!("/forms/{DOMAIN}"))
        .header("origin", ORIGIN)
        .await
        .assert_ok()
        .assert_see(unavailable)
        .assert_dont_see(period);
    app.get(format!("/forms/{DOMAIN}/unknown"))
        .header("origin", ORIGIN)
        .await
        .assert_ok()
        .assert_see(unavailable)
        .assert_dont_see("already been submitted");
    app.get("/forms/missing.test/design")
        .header("origin", "https://missing.test")
        .await
        .assert_ok()
        .assert_see(unavailable)
        .assert_dont_see("North Wind");
    app.get(format!("/forms/www.{DOMAIN}/design"))
        .header("origin", ORIGIN)
        .await
        .assert_ok()
        .assert_see(unavailable)
        .assert_header_missing("access-control-allow-origin");
    app.get(format!("/forms/{DOMAIN}/design"))
        .await
        .assert_ok()
        .assert_see(unavailable)
        .assert_header_missing("access-control-allow-origin");
    app.get(format!("/forms/{DOMAIN}/design"))
        .header("origin", format!("https://www.{DOMAIN}"))
        .await
        .assert_ok()
        .assert_see(unavailable)
        .assert_dont_see(period);

    let build = app.get(format!("/forms/{DOMAIN}/build")).header("origin", ORIGIN).await;
    app.travel(2.seconds());
    let build_proof = input_value(&build.text(), "proof");
    post_form(
        &app,
        &format!("/forms/{DOMAIN}/design"),
        step_one(&build_proof, &token, "Ada", "new@x.test", "site"),
    )
    .await
    .assert_ok()
    .assert_see(unavailable);
    let mut tampered = proof.clone();
    tampered.push('x');
    post_form(
        &app,
        &format!("/forms/{DOMAIN}/design"),
        step_one(&tampered, &token, "Ada", "new@x.test", "site"),
    )
    .await
    .assert_ok()
    .assert_see(unavailable);

    let fast = app
        .get(format!("/forms/{DOMAIN}/design"))
        .header("origin", ORIGIN)
        .await;
    let fast_html = fast.text();
    post_form(
        &app,
        &format!("/forms/{DOMAIN}/design"),
        step_one(
            &input_value(&fast_html, "proof"),
            &input_value(&fast_html, "valid_from"),
            "Bot",
            "fast@x.test",
            "site",
        ),
    )
    .await
    .assert_ok()
    .assert_see(unavailable);
    let mut filled = step_one(&proof, &token, "Bot", "bot@x.test", "site");
    filled.retain(|(key, _)| key != "my_name");
    filled.push(("my_name".to_owned(), "bot".to_owned()));
    post_form(&app, &format!("/forms/{DOMAIN}/design"), filled)
        .await
        .assert_ok()
        .assert_see(unavailable);

    app.request(laravel::http::Method::OPTIONS, format!("/forms/{DOMAIN}/design"))
        .header("origin", ORIGIN)
        .await
        .assert_status(204)
        .assert_header("access-control-allow-origin", ORIGIN)
        .assert_header_missing("access-control-allow-credentials");

    assert_eq!(Application::query().count().await?, 1);

    Ok(())
}

#[laravel::test]
async fn the_eleventh_post_and_a_closed_tenant_use_the_sentences_they_earned(
    app: laravel::Application,
) -> laravel::Result<()> {
    let owner = user().await?;
    let team = team_for(&owner, "North Wind", "north-wind").await?;
    let tenant = accepting_tenant(&team, DOMAIN, "quiet-brand").await?;
    let sibling = accepting_tenant(&team, "sibling.example", "sibling-brand").await?;
    let (proof, token) = proof_and_token(&app).await?;
    for index in 1..=10 {
        post_form(
            &app,
            &format!("/forms/{DOMAIN}/design"),
            step_one(&proof, &token, "Ada", &format!("ada{index}@x.test"), "site"),
        )
        .await
        .assert_ok()
        .assert_see("Ada");
    }
    post_form(
        &app,
        &format!("/forms/{DOMAIN}/design"),
        step_one(&proof, &token, "Ada", "ada11@x.test", "site"),
    )
    .await
    .assert_ok()
    .assert_see("This form is unavailable.")
    .assert_dont_see("Applications for this period have ended");
    assert_eq!(Application::query().count().await?, 10);

    let mut closed = tenant;
    update!(closed {
        deleted_at: laravel::now()
    })
    .await?;
    let fresh = app
        .get(format!("/forms/{DOMAIN}/design"))
        .header("origin", ORIGIN)
        .await;
    fresh
        .assert_ok()
        .assert_see("Applications for this period have ended. Check back later.")
        .assert_dont_see("name=\"applicant_name\"")
        .assert_dont_see("North Wind");
    app.get(format!("/forms/{DOMAIN}/design"))
        .header("origin", "https://other.example")
        .await
        .assert_ok()
        .assert_see("This form is unavailable.")
        .assert_dont_see("period have ended");
    app.get(format!("/forms/{DOMAIN}/unknown"))
        .header("origin", ORIGIN)
        .await
        .assert_ok()
        .assert_see("This form is unavailable.")
        .assert_dont_see("period have ended");
    app.get("/forms/sibling.example/design")
        .header("origin", "https://sibling.example")
        .await
        .assert_ok()
        .assert_see("site")
        .assert_see("name=\"proof\"");

    let operator = operator().await?;
    work_in(team.id);
    let open_team = Team::query().find(team.id).await?.unwrap();
    tenancy::pause_team(&operator, open_team).await?;
    app.get("/forms/sibling.example/design")
        .header("origin", "https://sibling.example")
        .await
        .assert_ok()
        .assert_see("Applications for this period have ended. Check back later.");
    tenancy::resume_team(&operator, Team::query().find(team.id).await?.unwrap()).await?;
    work_in(team.id);
    tenancy::close_team(&owner, Team::query().find(team.id).await?.unwrap()).await?;
    app.get("/forms/sibling.example/design")
        .header("origin", "https://sibling.example")
        .await
        .assert_ok()
        .assert_see("Applications for this period have ended. Check back later.")
        .assert_dont_see("name=\"proof\"");

    let _ = sibling;
    Ok(())
}

#[laravel::test]
async fn an_over_limit_post_on_a_closed_tenant_stays_generic(app: laravel::Application) -> laravel::Result<()> {
    let owner = user().await?;
    let team = team_for(&owner, "North Wind", "north-wind").await?;
    let tenant = accepting_tenant(&team, DOMAIN, "quiet-brand").await?;
    let (proof, token) = proof_and_token(&app).await?;
    let mut tenant = tenant;
    update!(tenant {
        deleted_at: laravel::now()
    })
    .await?;
    for index in 1..=10 {
        post_form(
            &app,
            &format!("/forms/{DOMAIN}/design"),
            step_one(&proof, &token, "Ada", &format!("ada{index}@x.test"), "site"),
        )
        .await
        .assert_see("Applications for this period have ended. Check back later.");
    }
    post_form(
        &app,
        &format!("/forms/{DOMAIN}/design"),
        step_one(&proof, &token, "Ada", "ada11@x.test", "site"),
    )
    .await
    .assert_ok()
    .assert_see("This form is unavailable.")
    .assert_dont_see("period have ended");
    assert_eq!(Application::query().count().await?, 0);

    Ok(())
}

#[laravel::test]
async fn a_genuine_form_keeps_posted_answers_when_a_field_or_the_proof_fails(
    app: laravel::Application,
) -> laravel::Result<()> {
    let owner = user().await?;
    let team = team_for(&owner, "North Wind", "north-wind").await?;
    accepting_tenant(&team, DOMAIN, "quiet-brand").await?;
    let (proof, token) = proof_and_token(&app).await?;
    let missing = post_form(
        &app,
        &format!("/forms/{DOMAIN}/design"),
        step_one(&proof, &token, "", "ada@x.test", "site"),
    )
    .await;
    missing
        .assert_ok()
        .assert_see("Enter your name.")
        .assert_see("ada@x.test")
        .assert_see("name=\"applicant_name\"");
    assert_eq!(Application::query().count().await?, 0);

    let bad_objective = post_form(
        &app,
        &format!("/forms/{DOMAIN}/design"),
        step_one(&proof, &token, "Ada", "ada@x.test", "nope"),
    )
    .await;
    bad_objective
        .assert_ok()
        .assert_see("Choose an objective.")
        .assert_see("Ada");

    let bad_campaign = post_form(
        &app,
        &format!("/forms/{DOMAIN}/design"),
        fields(&[
            ("applicant_name", "Ada"),
            ("email", "ada@x.test"),
            ("objective", "site"),
            ("step", "1"),
            ("proof", &proof),
            ("campaign", "not-json"),
            ("my_name", ""),
            ("valid_from", &token),
        ]),
    )
    .await;
    bad_campaign
        .assert_ok()
        .assert_see("Enter campaign details as JSON.")
        .assert_see("Ada");
    assert_eq!(Application::query().count().await?, 0);

    app.travel(3.hours());
    let expired = post_form(
        &app,
        &format!("/forms/{DOMAIN}/design"),
        step_one(&proof, &token, "Ada", "ada@x.test", "site"),
    )
    .await;
    expired
        .assert_ok()
        .assert_see("Request a fresh form.")
        .assert_see("Ada")
        .assert_see("ada@x.test")
        .assert_see("name=\"proof\"");
    assert_eq!(Application::query().count().await?, 0);

    app.travel(25.hours());
    post_form(
        &app,
        &format!("/forms/{DOMAIN}/design"),
        step_one(&proof, &token, "Ada", "ada@x.test", "site"),
    )
    .await
    .assert_ok()
    .assert_see("This form is unavailable.")
    .assert_dont_see("Request a fresh form.");

    Ok(())
}

#[laravel::test]
async fn a_signed_in_crm_user_is_not_attached_to_the_public_form(app: laravel::Application) -> laravel::Result<()> {
    let owner = user().await?;
    let team = team_for(&owner, "North Wind", "north-wind").await?;
    accepting_tenant(&team, DOMAIN, "quiet-brand").await?;
    let (proof, token) = proof_and_token(&app).await?;
    let before = User::query().count().await?;
    let response = post_form(
        &app,
        &format!("/forms/{DOMAIN}/design"),
        step_one(&proof, &token, "Visitor", "visitor@x.test", "site"),
    )
    .acting_as(&owner)
    .await;
    response.assert_ok();
    assert!(response.header("set-cookie").is_none());
    assert_eq!(User::query().count().await?, before);
    let row = Application::query().first().await?.unwrap();
    assert_eq!(row.email, "visitor@x.test");
    assert_ne!(row.email, owner.email);

    Ok(())
}

#[laravel::test]
async fn a_shelved_niche_form_stores_nothing(app: laravel::Application) -> laravel::Result<()> {
    let owner = user().await?;
    let team = team_for(&owner, "North Wind", "north-wind").await?;
    let tenant = accepting_tenant(&team, DOMAIN, "quiet-brand").await?;
    create!(Application {
        team_id: team.id,
        tenant_id: tenant.id,
        email: "ada@x.test".to_owned(),
        applicant_name: "Ada".to_owned(),
        specialty: Some("design".to_owned()),
        objective: Some("site".to_owned()),
        form: app::models::ApplicationForm::Niche,
        status: ApplicationStatus::Shelved,
    })
    .await?;
    let (proof, token) = proof_and_token(&app).await?;

    post_form(
        &app,
        &format!("/forms/{DOMAIN}/design"),
        step_one(&proof, &token, "Changed", "ada@x.test", "brand"),
    )
    .await
    .assert_ok()
    .assert_see("This application has already been submitted and is in the approval process.")
    .assert_dont_see("name=\"applicant_name\"");
    assert_eq!(Application::query().count().await?, 1);
    assert_eq!(
        Application::query().first().await?.unwrap().status,
        ApplicationStatus::Shelved
    );

    Ok(())
}

#[laravel::test]
async fn an_accepted_email_can_start_another_niche_application(app: laravel::Application) -> laravel::Result<()> {
    let owner = user().await?;
    let team = team_for(&owner, "North Wind", "north-wind").await?;
    let tenant = accepting_tenant(&team, DOMAIN, "quiet-brand").await?;
    create!(Application {
        team_id: team.id,
        tenant_id: tenant.id,
        email: "cara@x.test".to_owned(),
        applicant_name: "Cara".to_owned(),
        specialty: Some("design".to_owned()),
        objective: Some("site".to_owned()),
        form: app::models::ApplicationForm::Niche,
        status: ApplicationStatus::Accepted,
    })
    .await?;
    let (proof, token) = proof_and_token(&app).await?;

    post_form(
        &app,
        &format!("/forms/{DOMAIN}/design"),
        step_one(&proof, &token, "Cara Again", "cara@x.test", "site"),
    )
    .await
    .assert_ok()
    .assert_see("Cara Again")
    .assert_dont_see("already been submitted");
    assert_eq!(
        Application::query()
            .filter(Application::email.eq("cara@x.test") & Application::status.eq(ApplicationStatus::Started))
            .count()
            .await?,
        1
    );

    Ok(())
}
