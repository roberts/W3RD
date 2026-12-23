use std::net::IpAddr;

use laravel::prelude::*;
use laravel::rate_limit::{self, Limit};
use laravel::validation::{InvalidInput, ValidRequest};
use serde::Serialize;
use serde_json::{Map, Value};

use crate::actions::applications::{self, ListedSpecialty, ProofCheck, PublicWrite, QuestionChoice, StepDraft};
use crate::config::tenancy::Tenancy;
use crate::models::{Team, Tenant};

#[laravel::input]
#[validate(anyone)]
pub struct FormPost {
    applicant_name: Option<String>,
    email: Option<String>,
    objective: Option<String>,
    timeline: Option<String>,
    stage: Option<String>,
    budget: Option<String>,
    brief: Option<String>,
    step: Option<String>,
    proof: Option<String>,
    campaign: Option<String>,
}

pub async fn missing_specialty(Params(domain): Params<String>, request: Request) -> laravel::Result<Response> {
    render(request, domain, String::new(), None).await
}

pub async fn show(
    Params((domain, specialty)): Params<(String, String)>,
    request: Request,
) -> laravel::Result<Response> {
    render(request, domain, specialty, None).await
}

pub async fn store(
    Params((domain, specialty)): Params<(String, String)>,
    input: ValidRequest<FormPost>,
) -> laravel::Result<Response> {
    let (input, request) = input.into_parts();
    render(request, domain, specialty, Some(input)).await
}

async fn render(
    request: Request,
    domain: String,
    specialty: String,
    input: Option<FormPost>,
) -> laravel::Result<Response> {
    let domain = domain.to_ascii_lowercase();
    let posted = input.as_ref().map(posted_values).unwrap_or_default();
    let crm = laravel::config().section::<Tenancy>().crm_host.to_ascii_lowercase();
    if request.host().to_ascii_lowercase() != crm {
        return Ok(notice(applications::UNAVAILABLE));
    }
    let Some(tenant) = applications::tenant_for_domain(&domain).await? else {
        return Ok(notice(applications::UNAVAILABLE));
    };
    if Team::query()
        .filter(Team::launch_tenant_id.eq(tenant.id))
        .exists()
        .await?
    {
        return Ok(notice(applications::UNAVAILABLE));
    }

    // Pace runs once the domain matches, before a closed tenant can reveal itself.
    if input.is_some() && pace_blocked(&tenant, request.ip()).await? {
        return Ok(notice(applications::UNAVAILABLE));
    }

    let Some(listed) = applications::listed_specialty(&tenant, &specialty) else {
        return Ok(notice(applications::UNAVAILABLE));
    };
    if !applications::is_accepting(&tenant).await? {
        return Ok(notice(applications::PERIOD_ENDED));
    }

    let show = |step, fresh, errors| {
        form_page(FormPage {
            tenant: &tenant,
            domain: &domain,
            specialty: &specialty,
            listed: &listed,
            posted: &posted,
            step,
            fresh,
            errors,
        })
    };

    let Some(input) = input else {
        return show(1, false, Map::new());
    };

    match applications::check_proof(input.proof.as_deref().unwrap_or(""), tenant.id, &domain, &specialty) {
        ProofCheck::Invalid => return Ok(notice(applications::UNAVAILABLE)),
        ProofCheck::Expired => {
            let step = if input.step.as_deref() == Some("2") { 2 } else { 1 };
            return show(step, true, Map::new());
        }
        ProofCheck::Valid => {}
    }

    let email = text(&input.email);
    if let Some(gate) = applications::email_gate(tenant.id, &email).await? {
        return Ok(notice(sentence(gate)));
    }

    let step_two = input.step.as_deref() == Some("2");
    let mut errors = Map::new();
    let campaign = match parse_campaign(input.campaign.as_deref()) {
        Ok(value) => value,
        Err(message) => {
            errors.insert("campaign".to_owned(), messages(&message));
            None
        }
    };
    // Step 2 finds the started row by email. Name and objective already live on that row.
    if !step_two && text(&input.applicant_name).is_empty() {
        errors.insert("applicant_name".to_owned(), messages("Enter your name."));
    }
    if !email.contains('@') || email.contains(' ') {
        errors.insert("email".to_owned(), messages("Enter an email address."));
    }
    if !step_two
        && !listed
            .objectives
            .iter()
            .any(|objective| objective == &text(&input.objective))
    {
        errors.insert("objective".to_owned(), messages("Choose an objective."));
    }
    if step_two {
        require_choice(&mut errors, &listed, "timeline", input.timeline.as_deref());
        require_choice(&mut errors, &listed, "stage", input.stage.as_deref());
        require_choice(&mut errors, &listed, "budget", input.budget.as_deref());
        if text(&input.brief).is_empty() {
            errors.insert("brief".to_owned(), messages("Enter a brief."));
        }
    }
    let step = if step_two { 2 } else { 1 };
    if !errors.is_empty() {
        return show(step, false, errors);
    }

    let draft = StepDraft {
        applicant_name: text(&input.applicant_name),
        email,
        objective: text(&input.objective),
        campaign,
        timeline: input.timeline.clone(),
        stage: input.stage.clone(),
        budget: input.budget.clone(),
        brief: input.brief.clone().map(|value| value.trim().to_owned()),
    };
    let write = if step_two {
        applications::save_step_two(&tenant, &specialty, &listed.questions, draft).await
    } else {
        applications::save_step_one(&tenant, &specialty, draft).await
    };
    match write {
        Ok(PublicWrite::Saved) => show(2, false, Map::new()),
        Ok(other) => Ok(notice(sentence(other))),
        Err(error) => match error.downcast_ref::<InvalidInput>() {
            Some(invalid) => {
                let mut errors = Map::new();
                for (field, field_messages) in invalid.errors() {
                    errors.insert(field.clone(), Value::from(field_messages.clone()));
                }
                show(step, false, errors)
            }
            None => Err(error),
        },
    }
}

async fn pace_blocked(tenant: &Tenant, ip: IpAddr) -> laravel::Result<bool> {
    let key = format!("forms:{}:{ip}", tenant.id);
    Ok(rate_limit::attempt(&key, Limit::per_hour(10)).await?.is_err())
}

fn sentence(write: PublicWrite) -> &'static str {
    match write {
        PublicWrite::AlreadySubmitted => applications::ALREADY_SUBMITTED,
        PublicWrite::JoinWaiting => applications::JOIN_SENT,
        PublicWrite::Saved => "",
    }
}

fn notice(text: &str) -> Response {
    page(FormView {
        notice: text.to_owned(),
        show_form: false,
        fresh: false,
        step: 1,
        domain: String::new(),
        specialty: String::new(),
        objectives: Vec::new(),
        questions: Vec::new(),
        proof: String::new(),
        applicant_name: String::new(),
        email: String::new(),
        objective: String::new(),
        timeline: String::new(),
        stage: String::new(),
        budget: String::new(),
        brief: String::new(),
        errors: Value::Object(Map::new()),
    })
}

struct FormPage<'a> {
    tenant: &'a Tenant,
    domain: &'a str,
    specialty: &'a str,
    listed: &'a ListedSpecialty,
    posted: &'a Posted,
    step: u8,
    fresh: bool,
    errors: Map<String, Value>,
}

fn form_page(form: FormPage<'_>) -> laravel::Result<Response> {
    let proof = applications::issue_proof(form.tenant.id, form.domain, form.specialty)?;
    Ok(page(FormView {
        notice: String::new(),
        show_form: true,
        fresh: form.fresh,
        step: form.step,
        domain: form.domain.to_owned(),
        specialty: form.specialty.to_owned(),
        objectives: form.listed.objectives.clone(),
        questions: form.listed.questions.iter().map(QuestionView::from).collect(),
        proof,
        applicant_name: form.posted.applicant_name.clone(),
        email: form.posted.email.clone(),
        objective: form.posted.objective.clone(),
        timeline: form.posted.timeline.clone(),
        stage: form.posted.stage.clone(),
        budget: form.posted.budget.clone(),
        brief: form.posted.brief.clone(),
        errors: Value::Object(form.errors),
    }))
}

fn page(view_data: FormView) -> Response {
    view("forms.show", view_data)
        .with_header("content-type", "text/html; charset=utf-8")
        .into_response()
}

fn posted_values(input: &FormPost) -> Posted {
    Posted {
        applicant_name: text(&input.applicant_name),
        email: text(&input.email),
        objective: text(&input.objective),
        timeline: text(&input.timeline),
        stage: text(&input.stage),
        budget: text(&input.budget),
        brief: text(&input.brief),
    }
}

fn text(value: &Option<String>) -> String {
    value.as_deref().unwrap_or("").trim().to_owned()
}

fn messages(message: &str) -> Value {
    Value::Array(vec![Value::String(message.to_owned())])
}

fn require_choice(errors: &mut Map<String, Value>, listed: &ListedSpecialty, key: &str, value: Option<&str>) {
    let Some(question) = listed.questions.iter().find(|question| question.key == key) else {
        errors.insert(key.to_owned(), messages("That question is not on this form."));
        return;
    };
    let value = value.unwrap_or("").trim();
    if !question.choices.iter().any(|choice| choice == value) {
        errors.insert(key.to_owned(), messages("Choose an answer."));
    }
}

fn parse_campaign(value: Option<&str>) -> Result<Option<Value>, String> {
    let Some(value) = value.map(str::trim).filter(|value| !value.is_empty()) else {
        return Ok(None);
    };
    serde_json::from_str(value)
        .map(Some)
        .map_err(|_| "Enter campaign details as JSON.".to_owned())
}

#[derive(Clone, Default)]
struct Posted {
    applicant_name: String,
    email: String,
    objective: String,
    timeline: String,
    stage: String,
    budget: String,
    brief: String,
}

#[derive(Serialize)]
struct FormView {
    notice: String,
    show_form: bool,
    fresh: bool,
    step: u8,
    domain: String,
    specialty: String,
    objectives: Vec<String>,
    questions: Vec<QuestionView>,
    proof: String,
    applicant_name: String,
    email: String,
    objective: String,
    timeline: String,
    stage: String,
    budget: String,
    brief: String,
    errors: Value,
}

#[derive(Clone, Serialize)]
struct QuestionView {
    key: String,
    label: String,
    choices: Vec<String>,
}

impl From<&QuestionChoice> for QuestionView {
    fn from(question: &QuestionChoice) -> Self {
        Self {
            key: question.key.clone(),
            label: question.label.clone(),
            choices: question.choices.clone(),
        }
    }
}
