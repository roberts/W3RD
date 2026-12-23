use std::collections::HashSet;

use laravel::db::{self};
use laravel::mail::{self};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::validation::InvalidInput;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::actions::tenancy::{self, TeamMemory};
use crate::http::handlers::join_offers;
use crate::mail::application_approved::ApplicationApproved;
use crate::mail::application_received::ApplicationReceived;
use crate::models::{
    Application, ApplicationForm, ApplicationStatus, Invitation, JoinOffer, Team, TeamRoleName, Tenant, User,
};
use crate::support::tenancy::TenantType;

pub const UNAVAILABLE: &str = "This form is unavailable.";
pub const PERIOD_ENDED: &str = "Applications for this period have ended. Check back later.";
pub const ALREADY_SUBMITTED: &str = "This application has already been submitted and is in the approval process.";
pub const JOIN_SENT: &str = "A join message was already sent.";
pub const FRESH_FORM: &str = "Request a fresh form.";
pub const NEW_APPROVAL: &str = "A new approval is required.";

const NICHE_KEYS: [&str; 3] = ["timeline", "stage", "budget"];

#[derive(Debug, Serialize, Deserialize)]
struct FormProof {
    tenant_id: i64,
    domain: String,
    specialty: String,
    expires_at: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SpecialtyChoice {
    pub specialty: String,
    pub objectives: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QuestionChoice {
    pub key: String,
    pub label: String,
    pub choices: Vec<String>,
}

#[derive(Debug, Clone)]
pub struct ListedSpecialty {
    pub objectives: Vec<String>,
    pub questions: Vec<QuestionChoice>,
}

pub enum ProofCheck {
    Valid,
    Expired,
    Invalid,
}

pub enum PublicWrite {
    Saved,
    AlreadySubmitted,
    JoinWaiting,
}

pub struct LaunchDraft {
    pub team_name: String,
    pub team_slug: String,
    pub pitch: String,
}

pub struct StepDraft {
    pub applicant_name: String,
    pub email: String,
    pub objective: String,
    pub campaign: Option<Value>,
    pub timeline: Option<String>,
    pub stage: Option<String>,
    pub budget: Option<String>,
    pub brief: Option<String>,
}

pub enum JoinOutcome {
    MemberAdded,
    AlreadyBelongs,
    Founded,
    FoundedAgain,
    PeriodEnded,
    NeedsApproval,
    InvitationAccepted,
    InvitationKept,
}

pub fn issue_proof(tenant_id: i64, domain: &str, specialty: &str) -> laravel::Result<String> {
    laravel::crypt::encrypt(FormProof {
        tenant_id,
        domain: domain.to_owned(),
        specialty: specialty.to_owned(),
        expires_at: laravel::now().plus(2.hours()).timestamp().as_second(),
    })
}

pub fn check_proof(token: &str, tenant_id: i64, domain: &str, specialty: &str) -> ProofCheck {
    let Ok(proof) = laravel::crypt::decrypt::<FormProof>(token) else {
        return ProofCheck::Invalid;
    };
    if proof.tenant_id != tenant_id || proof.domain != domain || proof.specialty != specialty {
        return ProofCheck::Invalid;
    }
    if proof.expires_at < laravel::now().timestamp().as_second() {
        ProofCheck::Expired
    } else {
        ProofCheck::Valid
    }
}

pub async fn tenant_for_domain(domain: &str) -> laravel::Result<Option<Tenant>> {
    Tenant::query()
        .filter(Tenant::domain.eq(domain.to_ascii_lowercase()))
        .first()
        .await
}

pub async fn is_accepting(tenant: &Tenant) -> laravel::Result<bool> {
    if tenant.domain.is_none() || !tenant.is_open() {
        return Ok(false);
    }
    let Some(team) = Team::query().find(tenant.team_id).await? else {
        return Ok(false);
    };
    Ok(team.is_open())
}

pub fn listed_specialty(tenant: &Tenant, specialty: &str) -> Option<ListedSpecialty> {
    let choices: Vec<SpecialtyChoice> = tenant
        .step_one_choices
        .as_ref()
        .and_then(|value| serde_json::from_value(value.clone()).ok())?;
    let choice = choices.into_iter().find(|choice| choice.specialty == specialty)?;
    let questions = tenant
        .step_two_choices
        .as_ref()
        .and_then(|value| serde_json::from_value::<Vec<QuestionChoice>>(value.clone()).ok())
        .unwrap_or_default()
        .into_iter()
        .filter(|question| NICHE_KEYS.contains(&question.key.as_str()))
        .collect();
    Some(ListedSpecialty {
        objectives: choice.objectives,
        questions,
    })
}

/// A missing or unlisted specialty stays the generic sentence, including on a closed tenant.
pub async fn email_gate(tenant_id: i64, email: &str) -> laravel::Result<Option<PublicWrite>> {
    if email.is_empty() {
        return Ok(None);
    }
    let rows = Application::query()
        .filter(Application::tenant_id.eq(tenant_id) & Application::email.eq(email))
        .get()
        .await?;
    if rows.iter().any(|row| row.status == ApplicationStatus::Approved) {
        return Ok(Some(PublicWrite::JoinWaiting));
    }
    if rows
        .iter()
        .any(|row| matches!(row.status, ApplicationStatus::Submitted | ApplicationStatus::Shelved))
    {
        return Ok(Some(PublicWrite::AlreadySubmitted));
    }
    Ok(None)
}

pub async fn save_step_one(tenant: &Tenant, specialty: &str, draft: StepDraft) -> laravel::Result<PublicWrite> {
    let email = draft.email.clone();
    let name = draft.applicant_name.clone();
    let objective = draft.objective.clone();
    let campaign = draft.campaign.clone();
    let team_id = tenant.team_id;
    let tenant_id = tenant.id;
    let specialty = specialty.to_owned();

    db::transaction(async |_| {
        let rows = locked_rows(tenant_id, &email).await?;
        if rows.iter().any(|row| row.status == ApplicationStatus::Approved) {
            return Ok(PublicWrite::JoinWaiting);
        }
        if rows
            .iter()
            .any(|row| matches!(row.status, ApplicationStatus::Submitted | ApplicationStatus::Shelved))
        {
            return Ok(PublicWrite::AlreadySubmitted);
        }
        if let Some(mut row) = rows.into_iter().find(|row| row.status == ApplicationStatus::Started) {
            update!(row {
                applicant_name: name,
                email: email,
                specialty: Some(specialty),
                objective: Some(objective),
                campaign: campaign,
            })
            .await?;
            return Ok(PublicWrite::Saved);
        }

        create!(Application {
            team_id: team_id,
            tenant_id: tenant_id,
            email: email,
            applicant_name: name,
            specialty: Some(specialty),
            objective: Some(objective),
            campaign: campaign,
            form: ApplicationForm::Niche,
            status: ApplicationStatus::Started,
        })
        .await?;
        Ok(PublicWrite::Saved)
    })
    .await
}

pub async fn save_step_two(
    tenant: &Tenant,
    specialty: &str,
    questions: &[QuestionChoice],
    draft: StepDraft,
) -> laravel::Result<PublicWrite> {
    let email = draft.email.clone();
    let answers = answer_document(
        questions,
        draft.timeline.as_deref().unwrap_or(""),
        draft.stage.as_deref().unwrap_or(""),
        draft.budget.as_deref().unwrap_or(""),
    );
    let brief = draft.brief.clone().unwrap_or_default();
    let campaign = draft.campaign.clone();
    let tenant_id = tenant.id;
    let specialty = specialty.to_owned();

    let saved = db::transaction(async |_| {
        let rows = locked_rows(tenant_id, &email).await?;
        if rows.iter().any(|row| row.status == ApplicationStatus::Approved) {
            return Ok(PublicWrite::JoinWaiting);
        }
        if rows
            .iter()
            .any(|row| matches!(row.status, ApplicationStatus::Submitted | ApplicationStatus::Shelved))
        {
            return Ok(PublicWrite::AlreadySubmitted);
        }
        let Some(mut row) = rows.into_iter().find(|row| row.status == ApplicationStatus::Started) else {
            return Err(field_error("step", "Complete the first step before sending the rest."));
        };
        if row.specialty.as_deref() != Some(specialty.as_str()) {
            return Err(field_error("specialty", "This form is for a different specialty."));
        }
        let submitted_at = Some(laravel::now());
        if let Some(campaign) = campaign {
            update!(row {
                step_two_answers: Some(answers),
                brief: Some(brief),
                campaign: Some(campaign),
                status: ApplicationStatus::Submitted,
                submitted_at: submitted_at,
            })
            .await?;
        } else {
            update!(row {
                step_two_answers: Some(answers),
                brief: Some(brief),
                status: ApplicationStatus::Submitted,
                submitted_at: submitted_at,
            })
            .await?;
        }
        Ok(PublicWrite::Saved)
    })
    .await?;
    if matches!(saved, PublicWrite::Saved) {
        queue_receipt(&email, &tenant.name).await?;
    }

    Ok(saved)
}

pub async fn approve(user: &User, application_id: i64, team_slug: Option<String>) -> laravel::Result<()> {
    let decided_by = model_id(user)?;
    let queued = db::transaction(async |_| {
        let mut application = locked_application(application_id).await?;
        if !matches!(
            application.status,
            ApplicationStatus::Submitted | ApplicationStatus::Shelved
        ) {
            return Err(field_error("application", "This application already has a decision."));
        }
        let tenant = Tenant::query()
            .find(application.tenant_id)
            .await?
            .ok_or_else(|| laravel::abort(404))?;
        if application.form == ApplicationForm::Launch {
            approve_launch(decided_by, &mut application, team_slug).await?;
            return Ok(None);
        }
        if tenant.tenant_type == TenantType::Project {
            crate::actions::projects::open_from_application(user, &application).await?;
            update!(application {
                status: ApplicationStatus::Accepted,
                decided_by_user_id: Some(decided_by),
                decided_at: laravel::now(),
                tenant_type_at_approval: Some(tenant.tenant_type),
            })
            .await?;
            return Ok(None);
        }
        let now = laravel::now();
        update!(application {
            status: ApplicationStatus::Approved,
            decided_by_user_id: Some(decided_by),
            decided_at: now.clone(),
            tenant_type_at_approval: Some(tenant.tenant_type),
        })
        .await?;
        let offer = create!(JoinOffer {
            application_id: Some(application.id),
            expires_at: now.plus(7.days()),
        })
        .await?;
        Ok(Some((application, offer, tenant)))
    })
    .await?;
    if let Some((application, offer, tenant)) = queued {
        let team = Team::query()
            .find(application.team_id)
            .await?
            .ok_or_else(|| laravel::abort(404))?;
        queue_approval(&application, &offer, &team, &tenant).await?;
    }

    Ok(())
}

pub async fn decline(user: &User, application_id: i64) -> laravel::Result<()> {
    let decided_by = model_id(user)?;
    db::transaction(async |_| {
        let mut application = locked_application(application_id).await?;
        if !matches!(
            application.status,
            ApplicationStatus::Submitted | ApplicationStatus::Shelved
        ) {
            return Err(field_error("application", "This application already has a decision."));
        }
        update!(application {
            status: ApplicationStatus::Declined,
            decided_by_user_id: Some(decided_by),
            decided_at: laravel::now(),
        })
        .await?;
        Ok(())
    })
    .await
}

pub async fn resend(application_id: i64) -> laravel::Result<JoinOffer> {
    let (application, offer) = db::transaction(async |_| {
        let application = Application::query()
            .find(application_id)
            .await?
            .ok_or_else(|| laravel::abort(404))?;
        if application.status != ApplicationStatus::Approved {
            return Err(field_error("application", "This application is not waiting to join."));
        }
        let mut live = JoinOffer::query()
            .filter(
                JoinOffer::application_id.eq(application.id)
                    & JoinOffer::replaced_at.is_null()
                    & JoinOffer::consumed_at.is_null(),
            )
            .lock_for_update()
            .first()
            .await?
            .ok_or_else(|| field_error("application", "This application has no join message to send again."))?;
        let now = laravel::now();
        update!(live {
            replaced_at: now.clone()
        })
        .await?;
        let offer = create!(JoinOffer {
            application_id: Some(application.id),
            expires_at: now.plus(7.days()),
        })
        .await?;
        Ok((application, offer))
    })
    .await?;

    let tenant = Tenant::query()
        .find(application.tenant_id)
        .await?
        .ok_or_else(|| laravel::abort(404))?;
    let team = Team::query()
        .find(application.team_id)
        .await?
        .ok_or_else(|| laravel::abort(404))?;
    queue_approval(&application, &offer, &team, &tenant).await?;
    Ok(offer)
}

pub async fn finish_application(
    user: &User,
    offer_id: i64,
    name: String,
    slug: String,
    memory: &impl TeamMemory,
) -> laravel::Result<JoinOutcome> {
    let Some(offer) = JoinOffer::query().find(offer_id).await? else {
        return Ok(JoinOutcome::NeedsApproval);
    };
    if offer.application_id.is_none() || !offer.is_live() {
        return Ok(JoinOutcome::NeedsApproval);
    }
    let application = Application::query()
        .find(offer.application_id.unwrap_or(0))
        .await?
        .ok_or_else(|| laravel::abort(404))?;
    let tenant = Tenant::query()
        .find(application.tenant_id)
        .await?
        .ok_or_else(|| laravel::abort(404))?;
    let team = Team::query()
        .find(application.team_id)
        .await?
        .ok_or_else(|| laravel::abort(404))?;
    if !tenant.is_open() || team.is_closed() || team.suspended_at.is_some() {
        return Ok(JoinOutcome::PeriodEnded);
    }

    let stored_type = application.tenant_type_at_approval.unwrap_or(tenant.tenant_type);
    let outcome = if stored_type == TenantType::Founding {
        let existing = Team::query()
            .filter(Team::chairman_id.eq(model_id(user)?) & Team::source_tenant_id.eq(tenant.id))
            .first()
            .await?;
        let founded = tenancy::finish_founding_join(user, &tenant, stored_type, name, slug, memory).await?;
        if founded.is_none() {
            return Ok(JoinOutcome::PeriodEnded);
        }
        if existing.is_some() {
            JoinOutcome::FoundedAgain
        } else {
            JoinOutcome::Founded
        }
    } else {
        let role = tenancy::live_role(user, team.id).await?;
        let already = matches!(role, Some(TeamRoleName::Director | TeamRoleName::Member));
        let finished = tenancy::finish_member_join(user, &tenant, stored_type, memory).await?;
        if !finished {
            return Ok(JoinOutcome::PeriodEnded);
        }
        if already {
            JoinOutcome::AlreadyBelongs
        } else {
            JoinOutcome::MemberAdded
        }
    };

    consume_application(offer.id, application.id).await?;
    Ok(outcome)
}

pub async fn finish_invitation(user: &User, offer_id: i64, memory: &impl TeamMemory) -> laravel::Result<JoinOutcome> {
    let Some(offer) = JoinOffer::query().find(offer_id).await? else {
        return Ok(JoinOutcome::NeedsApproval);
    };
    let Some(invitation_id) = offer.invitation_id else {
        return Ok(JoinOutcome::NeedsApproval);
    };
    if !offer.is_live() {
        return Ok(JoinOutcome::NeedsApproval);
    }
    let invitation = Invitation::query()
        .find(invitation_id)
        .await?
        .ok_or_else(|| laravel::abort(404))?;
    let team = Team::query()
        .find(invitation.team_id)
        .await?
        .ok_or_else(|| laravel::abort(404))?;
    if team.is_closed() {
        return Ok(JoinOutcome::PeriodEnded);
    }

    let role = tenancy::live_role(user, team.id).await?;
    let already = matches!(role, Some(TeamRoleName::Director | TeamRoleName::Member));
    if let Err(error) = tenancy::accept_invitation(user, invitation.id, memory).await {
        if team.is_closed() {
            return Ok(JoinOutcome::PeriodEnded);
        }
        return Err(error);
    }

    let mut offer = offer;
    update!(offer {
        consumed_at: laravel::now()
    })
    .await?;
    Ok(if already {
        JoinOutcome::InvitationKept
    } else {
        JoinOutcome::InvitationAccepted
    })
}

pub async fn account_for_join(
    email: &str,
    provider: &str,
    provider_id: &str,
    name: String,
    mark: i64,
) -> laravel::Result<Option<User>> {
    if let Some(mut existing) = User::query().filter(User::email.eq(email)).first().await? {
        if existing.provider_id.is_none() {
            update!(existing {
                provider: Some(provider.to_owned()),
                provider_id: Some(provider_id.to_owned()),
                name: name,
            })
            .await?;
            return Ok(Some(existing));
        }
        if existing.provider.as_deref() == Some(provider) && existing.provider_id.as_deref() == Some(provider_id) {
            return Ok(Some(existing));
        }
        return Ok(None);
    }

    Ok(Some(
        create!(User {
            name: name,
            email: email.to_owned(),
            password: format!("x-{provider_id}-{mark}"),
            provider: Some(provider.to_owned()),
            provider_id: Some(provider_id.to_owned()),
            email_verified_at: laravel::now(),
        })
        .await?,
    ))
}

pub fn join_url(offer: &JoinOffer) -> laravel::Result<String> {
    laravel::url::temporary_signed_route(join_offers::show, offer.expires_at, offer.id)
}

pub fn validate_choice_documents(step_one: &Option<Value>, step_two: &Option<Value>) -> laravel::Result<()> {
    if let Some(value) = step_one {
        let choices: Vec<SpecialtyChoice> = serde_json::from_value(value.clone())
            .map_err(|_| field_error("step_one_choices", "Enter a specialty list."))?;
        let mut seen = HashSet::new();
        for choice in choices {
            if choice.specialty.trim().is_empty() || !seen.insert(choice.specialty) {
                return Err(field_error("step_one_choices", "Each specialty needs its own name."));
            }
        }
    }
    if let Some(value) = step_two {
        let questions: Vec<QuestionChoice> = serde_json::from_value(value.clone())
            .map_err(|_| field_error("step_two_choices", "Enter the step 2 questions."))?;
        let mut seen = HashSet::new();
        for question in questions {
            if !NICHE_KEYS.contains(&question.key.as_str()) {
                return Err(field_error("step_two_choices", "That question is not on this form."));
            }
            if question.label.trim().is_empty() || !seen.insert(question.key) {
                return Err(field_error("step_two_choices", "Each question needs its own key."));
            }
        }
    }
    Ok(())
}

fn answer_document(questions: &[QuestionChoice], timeline: &str, stage: &str, budget: &str) -> Value {
    let label = |key: &str| {
        questions
            .iter()
            .find(|question| question.key == key)
            .map(|question| question.label.clone())
            .unwrap_or_else(|| key.to_owned())
    };
    serde_json::json!([
        {"key": "timeline", "label": label("timeline"), "value": timeline},
        {"key": "stage", "label": label("stage"), "value": stage},
        {"key": "budget", "label": label("budget"), "value": budget},
    ])
}

async fn locked_rows(tenant_id: i64, email: &str) -> laravel::Result<Vec<Application>> {
    Application::query()
        .filter(Application::tenant_id.eq(tenant_id) & Application::email.eq(email))
        .lock_for_update()
        .get()
        .await
}

async fn locked_application(id: i64) -> laravel::Result<Application> {
    Application::query()
        .lock_for_update()
        .find(id)
        .await?
        .ok_or_else(|| laravel::abort(404))
}

async fn consume_application(offer_id: i64, application_id: i64) -> laravel::Result<()> {
    db::transaction(async |_| {
        let mut offer = JoinOffer::query()
            .find(offer_id)
            .await?
            .ok_or_else(|| laravel::abort(404))?;
        let mut application = Application::query()
            .find(application_id)
            .await?
            .ok_or_else(|| laravel::abort(404))?;
        let now = laravel::now();
        update!(offer {
            consumed_at: now.clone()
        })
        .await?;
        if application.status != ApplicationStatus::Joined {
            update!(application {
                status: ApplicationStatus::Joined,
                joined_at: now,
            })
            .await?;
        }
        Ok(())
    })
    .await
}

async fn queue_approval(
    application: &Application,
    offer: &JoinOffer,
    team: &Team,
    tenant: &Tenant,
) -> laravel::Result<()> {
    mail::to(&application.email)
        .queue(ApplicationApproved {
            team_name: team.name.clone(),
            tenant_name: tenant.name.clone(),
            join_url: join_url(offer)?,
        })
        .await
}

pub async fn shelve(user: &User, application_id: i64) -> laravel::Result<()> {
    let decided_by = model_id(user)?;
    db::transaction(async |_| {
        let mut application = locked_application(application_id).await?;
        if application.status != ApplicationStatus::Submitted {
            return Ok(());
        }
        update!(application {
            status: ApplicationStatus::Shelved,
            decided_by_user_id: Some(decided_by),
            decided_at: laravel::now(),
        })
        .await?;
        Ok(())
    })
    .await
}

pub async fn store_launch(user: &User, farm: &Team, draft: LaunchDraft) -> laravel::Result<()> {
    let Some(tenant_id) = farm.launch_tenant_id else {
        laravel::abort!(404);
    };
    let user_id = model_id(user)?;
    let team_name = draft.team_name.trim().to_owned();
    let team_slug = draft.team_slug.trim().to_ascii_lowercase();
    if team_name.is_empty() {
        return Err(field_error("team_name", "Enter a display name."));
    }
    if team_slug.is_empty() {
        return Err(field_error("team_slug", "Enter a short name."));
    }
    if Team::query().filter(Team::slug.eq(&team_slug)).exists().await? {
        return Err(field_error("team_slug", "That short name is already in use."));
    }
    if launch_blocked(user_id, tenant_id).await? {
        return Err(field_error("team_slug", "This launch is still open."));
    }
    let waiting = Application::query()
        .filter(
            Application::user_id.eq(user_id)
                & Application::tenant_id.eq(tenant_id)
                & Application::form.eq(ApplicationForm::Launch)
                & Application::status.is_in([ApplicationStatus::Submitted, ApplicationStatus::Shelved]),
        )
        .exists()
        .await?;
    if waiting {
        return Err(field_error("team_name", "This launch is already in review."));
    }

    let email = user.email.clone();
    let name = user.name.clone();
    let pitch = draft.pitch;
    let farm_id = farm.id;
    let farm_name = farm.name.clone();
    db::transaction(async |_| {
        if Team::query().filter(Team::slug.eq(&team_slug)).exists().await? {
            return Err(field_error("team_slug", "That short name is already in use."));
        }
        if launch_blocked(user_id, tenant_id).await? {
            return Err(field_error("team_slug", "This launch is still open."));
        }
        create!(Application {
            team_id: farm_id,
            tenant_id: tenant_id,
            user_id: Some(user_id),
            email: email.clone(),
            applicant_name: name,
            team_name: Some(team_name),
            team_slug: Some(team_slug),
            brief: Some(pitch),
            form: ApplicationForm::Launch,
            status: ApplicationStatus::Submitted,
            submitted_at: Some(laravel::now()),
        })
        .await?;
        Ok(())
    })
    .await?;
    queue_receipt(&email, &farm_name).await?;

    Ok(())
}

async fn approve_launch(
    decided_by: i64,
    application: &mut Application,
    team_slug: Option<String>,
) -> laravel::Result<()> {
    let Some(user_id) = application.user_id else {
        laravel::abort!(404);
    };
    let applicant = User::query()
        .filter(User::id.eq(u64::try_from(user_id).unwrap_or(0)))
        .first()
        .await?
        .ok_or_else(|| laravel::abort(404))?;
    if launch_blocked(user_id, application.tenant_id).await? {
        return Err(field_error("team_slug", "This launch is still open."));
    }
    let replacement = team_slug
        .map(|value| value.trim().to_ascii_lowercase())
        .filter(|value| !value.is_empty());
    let slug = replacement
        .clone()
        .or_else(|| application.team_slug.clone())
        .unwrap_or_default();
    let name = application.team_name.clone().unwrap_or_default();
    if Team::query().filter(Team::slug.eq(&slug)).exists().await? {
        return Err(field_error("team_slug", "That short name is already in use."));
    }
    tenancy::open_launched_team(&applicant, name, slug.clone(), application.tenant_id).await?;
    let now = laravel::now();
    update!(application {
        team_slug: Some(slug),
        status: ApplicationStatus::Joined,
        decided_by_user_id: Some(decided_by),
        decided_at: now.clone(),
        joined_at: now,
    })
    .await?;

    Ok(())
}

async fn launch_blocked(user_id: i64, tenant_id: i64) -> laravel::Result<bool> {
    Team::query()
        .filter(Team::chairman_id.eq(user_id) & Team::source_tenant_id.eq(tenant_id) & Team::deleted_at.is_null())
        .exists()
        .await
}

async fn queue_receipt(email: &str, name: &str) -> laravel::Result<()> {
    mail::to(email)
        .queue(ApplicationReceived {
            sentence: format!("We received your application to {name}. It is in review."),
        })
        .await
}

fn model_id(user: &User) -> laravel::Result<i64> {
    i64::try_from(user.id).map_err(|_| laravel::Error::msg("The user id does not fit this record."))
}

fn field_error(field: &str, message: &str) -> laravel::Error {
    let mut errors = InvalidInput::new();
    errors.add(field, message);
    laravel::Error::from(errors)
}
