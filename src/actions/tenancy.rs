use laravel::db::{self, FromRow, col, values};
use laravel::mail::{self};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::validation::InvalidInput;
use serde::Serialize;
use spatie_permission::{Permission, Registrar, TeamRole};

use crate::config::tenancy::Tenancy;
use crate::mail::team_invitation::TeamInvitation;
use crate::models::{
    Enrollment, Invitation, InvitationRole, JoinOffer, Team, TeamRecord, TeamRoleName, TeamType, Tenant, User,
};
use crate::support::tenancy::{TenantType, bare_domain, guard_name, permission_names, permissions_for};

const MODEL_TYPE: &str = "user";

/// Where a request remembers the one team a person is working in.
pub trait TeamMemory {
    fn current_team_id(&self) -> Option<i64>;
    fn remember(&self, team_id: i64);
    fn forget(&self);
}

impl TeamMemory for Session {
    fn current_team_id(&self) -> Option<i64> {
        self.get("current_team_id")
    }

    fn remember(&self, team_id: i64) {
        self.put("current_team_id", team_id);
    }

    fn forget(&self) {
        Session::forget(self, "current_team_id");
    }
}

/// An in-memory working team for the join actions, which run outside a browser session.
#[derive(Debug, Default)]
pub struct Memory {
    team_id: std::cell::Cell<Option<i64>>,
}

impl Memory {
    pub fn new(team_id: Option<i64>) -> Self {
        Self {
            team_id: std::cell::Cell::new(team_id),
        }
    }

    pub fn team_id(&self) -> Option<i64> {
        self.team_id.get()
    }
}

impl TeamMemory for Memory {
    fn current_team_id(&self) -> Option<i64> {
        self.team_id.get()
    }

    fn remember(&self, team_id: i64) {
        self.team_id.set(Some(team_id));
    }

    fn forget(&self) {
        self.team_id.set(None);
    }
}

#[derive(Debug, FromRow, Serialize)]
pub struct RosterEntry {
    pub user_id: i64,
    pub name: String,
    pub email: String,
    pub role_name: String,
}

#[derive(Debug, Serialize)]
pub struct InvitationNotice {
    pub id: i64,
    pub team_name: String,
    pub role_name: String,
}

pub struct NewTenant {
    pub team_id: i64,
    pub name: String,
    pub slug: String,
    pub tenant_type: TenantType,
    pub domain: Option<String>,
    pub github_repo: Option<String>,
    pub step_one_choices: Option<serde_json::Value>,
    pub step_two_choices: Option<serde_json::Value>,
    pub priority: Option<i32>,
}

pub async fn ensure_catalog() -> laravel::Result<()> {
    let registrar = laravel::resolve::<Registrar<TeamRole>>().await?;
    let guard = guard_name();

    for name in permission_names() {
        let exists = Permission::query()
            .filter(Permission::name.eq(*name) & Permission::guard_name.eq(&guard))
            .exists()
            .await?;
        if !exists {
            registrar.create_permission(name, &guard).await?;
        }
    }

    for role_name in ["director", "member", "intern"] {
        let existing = TeamRole::query()
            .filter(TeamRole::name.eq(role_name) & TeamRole::guard_name.eq(&guard) & TeamRole::team_id.is_null())
            .first()
            .await?;
        let role = match existing {
            Some(role) => role,
            None => registrar.create_role(role_name, &guard, None).await?,
        };
        for permission in permissions_for(role_name) {
            registrar.role(&role).await?.give_permission_to(*permission).await?;
        }
    }

    Ok(())
}

pub async fn ensure_setup() -> laravel::Result<()> {
    ensure_catalog().await?;

    let config = laravel::config();
    let tenancy = config.section::<Tenancy>();
    let email = tenancy.operator_email.to_ascii_lowercase();
    let operator = match User::query().filter(User::email.eq(&email)).first().await? {
        Some(user) => user,
        None => {
            create!(User {
                name: "Drew Roberts",
                email: email.clone(),
                password: format!("unused-{email}"),
                provider: Some("x".to_owned()),
                provider_id: tenancy.operator_provider_id.clone(),
                email_verified_at: laravel::now(),
            })
            .await?
        }
    };

    if Team::query().filter(Team::is_primary.eq(true)).exists().await? {
        return Ok(());
    }

    let team = create!(Team {
        name: "W3RD frens",
        slug: "w3rd-frens",
        team_type: TeamType::Ordinary,
        is_primary: true,
        chairman_id: model_id(&operator)?,
    })
    .await?;
    assign_role(&operator, team.id, TeamRoleName::Director).await?;

    Ok(())
}

pub async fn create_team(user: &User, name: String, slug: String, memory: &impl TeamMemory) -> laravel::Result<Team> {
    let name = name.trim().to_owned();
    let slug = slug.trim().to_ascii_lowercase();
    require_text("name", &name, "Enter a display name.")?;
    require_text("slug", &slug, "Enter a short name.")?;

    let remembered = remembered_team(user, memory).await?;
    let team = db::transaction(async |_| {
        if Team::query().filter(Team::slug.eq(&slug)).exists().await? {
            return Err(field_error("slug", "That short name is already in use."));
        }

        let chairman_id = model_id(user)?;
        let team = create!(Team {
            name,
            slug,
            team_type: TeamType::Ordinary,
            is_primary: false,
            chairman_id,
        })
        .await?;
        assign_role(user, team.id, TeamRoleName::Director).await?;

        Ok(team)
    })
    .await?;

    if remembered.is_none() {
        memory.remember(team.id);
    }

    Ok(team)
}

pub async fn invite(user: &User, team: &Team, email: String, role: InvitationRole) -> laravel::Result<Invitation> {
    if !can_invite(user, team.id).await? || !team.is_open() {
        laravel::abort!(403);
    }

    let email = email.trim().to_ascii_lowercase();
    require_text("email", &email, "Enter an email address.")?;

    let invitation = db::transaction(async |_| {
        let pending = Invitation::query()
            .filter(
                Invitation::team_id.eq(team.id)
                    & Invitation::email.eq(&email)
                    & Invitation::accepted_at.is_null()
                    & Invitation::deleted_at.is_null()
                    & Invitation::expires_at.gt(laravel::now()),
            )
            .exists()
            .await?;
        if pending {
            return Err(field_error("email", "That email already has a pending invitation."));
        }

        let invitation = create!(Invitation {
            team_id: team.id,
            email,
            role_name: role,
            invited_by: model_id(user)?,
            expires_at: laravel::now().plus(7.days()),
        })
        .await?;
        let offer = create!(JoinOffer {
            invitation_id: Some(invitation.id),
            expires_at: invitation.expires_at,
        })
        .await?;
        let join_url = crate::actions::applications::join_url(&offer)?;
        Ok((invitation, join_url))
    })
    .await?;

    let (invitation, join_url) = invitation;
    mail::to(&invitation.email)
        .queue(TeamInvitation {
            team_name: team.name.clone(),
            inviter_name: user.name.clone(),
            join_url,
        })
        .await?;

    Ok(invitation)
}

pub async fn revoke_invitation(user: &User, mut invitation: Invitation) -> laravel::Result<()> {
    if !can_invite(user, invitation.team_id).await? {
        laravel::abort!(404);
    }

    update!(invitation {
        deleted_at: laravel::now()
    })
    .await?;

    Ok(())
}

pub async fn accept_invitation(
    user: &User,
    invitation_id: i64,
    memory: &impl TeamMemory,
) -> laravel::Result<Invitation> {
    let remembered = remembered_team(user, memory).await?;
    let invitation = db::transaction(async |_| {
        let mut invitation = Invitation::query()
            .find(invitation_id)
            .await?
            .ok_or_else(|| laravel::abort(404))?;
        let team = Team::query()
            .find(invitation.team_id)
            .await?
            .ok_or_else(|| laravel::abort(404))?;

        if !invitation.is_pending() || team.is_closed() {
            return Err(field_error("invitation", "This invitation can no longer be accepted."));
        }

        place_offered_role(user, team.id, invitation.role_name.as_team_role()).await?;
        update!(invitation {
            accepted_at: laravel::now()
        })
        .await?;

        Ok((invitation, team))
    })
    .await?;

    let (invitation, team) = invitation;
    if team.is_open() && remembered.is_none() {
        memory.remember(team.id);
    }

    Ok(invitation)
}

pub async fn remove_membership(actor: &User, team: &Team, member: &User) -> laravel::Result<()> {
    if !is_working_director(actor, team).await? {
        laravel::abort!(403);
    }

    end_membership(member, team.id).await
}

pub async fn leave_team(user: &User, team: &Team, memory: &impl TeamMemory) -> laravel::Result<()> {
    if memory.current_team_id() != Some(team.id) || live_role(user, team.id).await?.is_none() {
        laravel::abort!(404);
    }

    end_membership(user, team.id).await?;
    memory.forget();

    Ok(())
}

pub async fn change_role(actor: &User, team: &Team, member: &User, role: TeamRoleName) -> laravel::Result<()> {
    if !is_working_director(actor, team).await? {
        laravel::abort!(403);
    }

    let Some(current) = live_role(member, team.id).await? else {
        laravel::abort!(404);
    };

    if current == role {
        return Ok(());
    }

    let allowed = matches!(
        (current, role),
        (TeamRoleName::Intern, TeamRoleName::Member)
            | (TeamRoleName::Member, TeamRoleName::Director)
            | (TeamRoleName::Director, TeamRoleName::Member)
    );
    if !allowed {
        return Err(field_error("role_name", "That role change is not available."));
    }

    if team.chairman_id == model_id(member)? && role != TeamRoleName::Director {
        return Err(field_error(
            "role_name",
            "The chairman stays a director until the chair moves.",
        ));
    }

    db::transaction(async |_| {
        if current == TeamRoleName::Director && director_count(team.id).await? < 2_u64 {
            return Err(field_error("role_name", "The last director stays a director."));
        }

        assign_role(member, team.id, role).await
    })
    .await
}

pub async fn rename_team(user: &User, mut team: Team, name: String, slug: String) -> laravel::Result<Team> {
    if !is_working_director(user, &team).await? {
        laravel::abort!(404);
    }

    let name = name.trim().to_owned();
    let slug = slug.trim().to_ascii_lowercase();
    require_text("name", &name, "Enter a display name.")?;
    require_text("slug", &slug, "Enter a short name.")?;

    db::transaction(async |_| {
        if slug != team.slug && Team::query().filter(Team::slug.eq(&slug)).exists().await? {
            return Err(field_error("slug", "That short name is already in use."));
        }

        update!(team { name: name, slug: slug }).await?;

        Ok(team)
    })
    .await
}

pub async fn open_launched_team(
    applicant: &User,
    name: String,
    slug: String,
    source_tenant_id: i64,
) -> laravel::Result<Team> {
    let name = name.trim().to_owned();
    let slug = slug.trim().to_ascii_lowercase();
    require_text("team_name", &name, "Enter a display name.")?;
    require_text("team_slug", &slug, "Enter a short name.")?;
    if Team::query().filter(Team::slug.eq(&slug)).exists().await? {
        return Err(field_error("team_slug", "That short name is already in use."));
    }

    let chairman_id = model_id(applicant)?;
    let team = create!(Team {
        name,
        slug,
        team_type: TeamType::Founded,
        is_primary: false,
        chairman_id,
        source_tenant_id: Some(source_tenant_id),
    })
    .await?;
    assign_role(applicant, team.id, TeamRoleName::Director).await?;

    Ok(team)
}

pub struct TeamSettings {
    pub name: String,
    pub slug: String,
    pub address: String,
    pub login_blurb: Option<String>,
    pub join_landing: Option<String>,
    pub enrollment: Option<String>,
    pub admin_host: Option<String>,
    pub launch_tenant_id: Option<String>,
    pub primary_tenant_id: Option<String>,
    pub chairman_id: Option<String>,
    pub cmo_id: Option<String>,
}

pub async fn save_settings(user: &User, team: Team, input: TeamSettings) -> laravel::Result<Team> {
    let child = !team.is_primary && team.source_tenant_id.is_some() && team.admin_host.is_none();
    let has_host = team.admin_host.is_some();
    if child && input.enrollment.is_some() {
        return Err(field_error("enrollment", "A child team stays invite-only."));
    }
    if child && input.login_blurb.as_ref().is_some_and(|value| !value.trim().is_empty()) {
        return Err(field_error("login_blurb", "A child team has no login blurb."));
    }
    if child && input.admin_host.as_ref().is_some_and(|value| !value.trim().is_empty()) {
        return Err(field_error("admin_host", "A child team has no admin host."));
    }
    if has_host && input.join_landing.is_some() {
        return Err(field_error(
            "join_landing",
            "A team with an admin host does not store a join landing.",
        ));
    }

    let team = rename_team(user, team, input.name, input.slug).await?;
    let mut team = update_address(user, team, input.address).await?;

    if let Some(blurb) = input.login_blurb {
        let may_blurb = team.is_primary || has_host;
        if !may_blurb && !blurb.trim().is_empty() {
            return Err(field_error("login_blurb", "This team has no login blurb."));
        }
        if may_blurb {
            let blurb = blank_to_none(blurb);
            update!(team { login_blurb: blurb }).await?;
        }
    }

    if let Some(landing) = input.join_landing {
        let landing = blank_to_none(landing);
        update!(team { join_landing: landing }).await?;
    }

    if let Some(enrollment) = input.enrollment {
        if !has_host {
            return Err(field_error("enrollment", "Only a farm changes enrollment."));
        }
        let enrollment = match enrollment.as_str() {
            "open" => Enrollment::Open,
            "invite_only" => Enrollment::InviteOnly,
            _ => return Err(field_error("enrollment", "Choose invite-only or open.")),
        };
        update!(team { enrollment: enrollment }).await?;
    }

    if let Some(host) = input.admin_host {
        team = save_admin_host(team, &host).await?;
    }
    if let Some(raw) = input.launch_tenant_id {
        team = save_launch_tenant(team, &raw).await?;
    }
    if let Some(raw) = input.primary_tenant_id {
        team = save_primary_tenant(team, &raw).await?;
    }
    if let Some(raw) = input.chairman_id {
        team = save_chairman(user, team, &raw).await?;
    }
    if let Some(raw) = input.cmo_id {
        team = save_cmo(team, &raw).await?;
    }

    Ok(team)
}

fn blank_to_none(value: String) -> Option<String> {
    let value = value.trim().to_owned();
    if value.is_empty() { None } else { Some(value) }
}

async fn save_admin_host(mut team: Team, host: &str) -> laravel::Result<Team> {
    if host.trim().is_empty() {
        update!(team {
            admin_host: None::<String>
        })
        .await?;
        return Ok(team);
    }
    if !on_crm() {
        return Err(field_error("admin_host", "Set the admin host from the CRM."));
    }
    if !team.is_primary && team.source_tenant_id.is_some() && team.admin_host.is_none() {
        return Err(field_error("admin_host", "A child team has no admin host."));
    }
    let host = bare_domain(host)
        .map_err(field_error_msg("admin_host"))?
        .ok_or_else(|| field_error("admin_host", "Enter one bare domain, such as drewroberts.com."))?;
    let crm = laravel::config().section::<Tenancy>().crm_host.to_ascii_lowercase();
    if host.eq_ignore_ascii_case(&crm) {
        return Err(field_error("admin_host", "That host is the CRM."));
    }
    if Team::query()
        .filter(Team::admin_host.eq(&host) & Team::id.ne(team.id))
        .exists()
        .await?
    {
        return Err(field_error("admin_host", "That host is already an admin host."));
    }
    if Tenant::query().filter(Tenant::domain.eq(&host)).exists().await? {
        return Err(field_error("admin_host", "That host is a tenant domain."));
    }
    update!(team {
        admin_host: Some(host),
        join_landing: None::<String>,
    })
    .await?;

    Ok(team)
}

async fn save_launch_tenant(mut team: Team, raw: &str) -> laravel::Result<Team> {
    if raw.trim().is_empty() {
        return Ok(team);
    }
    if !on_crm() {
        return Err(field_error("launch_tenant_id", "Set the launch tenant from the CRM."));
    }
    let id = parse_id("launch_tenant_id", raw)?;
    let tenant = Tenant::query()
        .find(id)
        .await?
        .ok_or_else(|| field_error("launch_tenant_id", "Choose a tenant of this team."))?;
    if tenant.team_id != team.id || tenant.domain.is_some() || !tenant.is_open() {
        return Err(field_error(
            "launch_tenant_id",
            "Choose a tenant of this team with no public domain.",
        ));
    }
    update!(team {
        launch_tenant_id: Some(id)
    })
    .await?;

    Ok(team)
}

async fn save_primary_tenant(mut team: Team, raw: &str) -> laravel::Result<Team> {
    if raw.trim().is_empty() {
        update!(team {
            primary_tenant_id: None::<i64>
        })
        .await?;
        return Ok(team);
    }
    let id = parse_id("primary_tenant_id", raw)?;
    let tenant = Tenant::query()
        .find(id)
        .await?
        .ok_or_else(|| field_error("primary_tenant_id", "Choose a tenant of this team."))?;
    if tenant.team_id != team.id || tenant.domain.is_none() || !tenant.is_open() {
        return Err(field_error(
            "primary_tenant_id",
            "Choose a tenant of this team with a public domain.",
        ));
    }
    if team.launch_tenant_id == Some(id) {
        return Err(field_error("primary_tenant_id", "The launch tenant cannot be primary."));
    }
    update!(team {
        primary_tenant_id: Some(id)
    })
    .await?;

    Ok(team)
}

async fn save_chairman(actor: &User, mut team: Team, raw: &str) -> laravel::Result<Team> {
    if raw.trim().is_empty() {
        return Ok(team);
    }
    let id = parse_id("chairman_id", raw)?;
    if id == team.chairman_id {
        return Ok(team);
    }
    if model_id(actor)? != team.chairman_id {
        return Err(field_error("chairman_id", "Only the chairman names the next chairman."));
    }
    let Some(next) = User::query()
        .filter(User::id.eq(u64::try_from(id).unwrap_or(0)))
        .first()
        .await?
    else {
        return Err(field_error("chairman_id", "The chairman is a director."));
    };
    if live_role(&next, team.id).await? != Some(TeamRoleName::Director) {
        return Err(field_error("chairman_id", "The chairman is a director."));
    }
    update!(team { chairman_id: id }).await?;

    Ok(team)
}

async fn save_cmo(mut team: Team, raw: &str) -> laravel::Result<Team> {
    if raw.trim().is_empty() {
        update!(team { cmo_id: None::<i64> }).await?;
        return Ok(team);
    }
    let id = parse_id("cmo_id", raw)?;
    let Some(member) = User::query()
        .filter(User::id.eq(u64::try_from(id).unwrap_or(0)))
        .first()
        .await?
    else {
        return Err(field_error("cmo_id", "The CMO is a member or a director."));
    };
    if !matches!(
        live_role(&member, team.id).await?,
        Some(TeamRoleName::Director | TeamRoleName::Member)
    ) {
        return Err(field_error("cmo_id", "The CMO is a member or a director."));
    }
    update!(team { cmo_id: Some(id) }).await?;

    Ok(team)
}

fn parse_id(field: &str, raw: &str) -> laravel::Result<i64> {
    raw.trim()
        .parse()
        .map_err(|_| field_error(field, "Choose a person or a tenant."))
}

pub async fn update_address(user: &User, mut team: Team, address: String) -> laravel::Result<Team> {
    if !is_working_director(user, &team).await? {
        laravel::abort!(403);
    }

    let address = address.trim().to_ascii_lowercase();
    let address = if address.is_empty() { None } else { Some(address) };
    if let Some(address) = &address {
        let taken = Team::query()
            .filter(Team::address.eq(address) & Team::id.ne(team.id))
            .exists()
            .await?;
        if taken {
            return Err(field_error("address", "That address is already in use."));
        }
    }

    update!(team { address: address }).await?;

    Ok(team)
}

pub async fn close_team(user: &User, mut team: Team) -> laravel::Result<Team> {
    if team.is_primary {
        return Err(field_error("team", "The primary team stays open."));
    }
    if !is_working_director(user, &team).await? {
        laravel::abort!(404);
    }

    let now = laravel::now();
    db::transaction(async |_| {
        update!(team {
            deleted_at: now.clone()
        })
        .await?;
        db::table("invitations")
            .filter(col("team_id").eq(team.id) & col("accepted_at").is_null() & col("deleted_at").is_null())
            .update(values! { deleted_at: now })
            .await?;

        Ok(())
    })
    .await?;

    Ok(team)
}

pub async fn switch_team(user: &User, team_id: i64, memory: &impl TeamMemory) -> laravel::Result<Team> {
    let team = Team::query().find(team_id).await?.ok_or_else(|| laravel::abort(404))?;
    if !team.is_open() || !may_select(user, &team).await? {
        laravel::abort!(404);
    }

    memory.remember(team.id);

    Ok(team)
}

pub async fn on_farm_roster(user: &User, farm: &Team, team: &Team) -> laravel::Result<bool> {
    if live_role(user, team.id).await?.is_none() {
        return Ok(false);
    }
    if team.id == farm.id {
        return Ok(true);
    }

    is_child_of(team, farm.id).await
}

pub async fn farm_switch_list(user: &User, farm: &Team) -> laravel::Result<Vec<Team>> {
    let mut listed = Vec::new();
    for team in open_teams_for(user).await? {
        if on_farm_roster(user, farm, &team).await? {
            listed.push(team);
        }
    }

    Ok(listed)
}

pub async fn is_child_of(team: &Team, farm_id: i64) -> laravel::Result<bool> {
    let Some(source_id) = team.source_tenant_id else {
        return Ok(false);
    };

    Tenant::query()
        .filter(Tenant::id.eq(source_id) & Tenant::team_id.eq(farm_id))
        .exists()
        .await
}

async fn may_select(user: &User, team: &Team) -> laravel::Result<bool> {
    if let Some(farm_id) = laravel::context::get::<i64>("farm_team_id") {
        let Some(farm) = Team::query().find(farm_id).await? else {
            return Ok(false);
        };
        return on_farm_roster(user, &farm, team).await;
    }
    if on_crm() && is_superadmin(user) {
        return Ok(true);
    }

    Ok(live_role(user, team.id).await?.is_some())
}

pub fn remember_rendered(session: &Session, keys: &[String]) {
    session.put("rendered_items", keys.to_vec());
}

/// Grants director when this session's W3RD frens dashboard rendered the item.
pub async fn claim_rendered(user: &User, session: &Session, key: &str, team_id: i64) -> laravel::Result<bool> {
    let rendered: Vec<String> = session.get("rendered_items").unwrap_or_default();
    if !rendered.iter().any(|item| item == key) {
        return Ok(false);
    }
    let Some(primary) = primary_team().await? else {
        return Ok(false);
    };
    if live_role(user, primary.id).await? != Some(TeamRoleName::Director) {
        return Ok(false);
    }
    let Some(team) = Team::query().find(team_id).await? else {
        return Ok(false);
    };
    if !team.is_open() {
        return Ok(false);
    }
    if live_role(user, team.id).await? != Some(TeamRoleName::Director) {
        assign_role(user, team.id, TeamRoleName::Director).await?;
    }
    session.remember(team.id);

    Ok(true)
}

/// Redirect when this request granted a role or switched the working team.
pub async fn follow_item(user: &User, session: &Session, key: &str, team_id: i64) -> laravel::Result<bool> {
    let claimed = claim_rendered(user, session, key, team_id).await?;
    let away = current_working_id() != Some(team_id);
    if may_administer_on_host(user, team_id).await? && away {
        session.remember(team_id);
        return Ok(true);
    }

    Ok(claimed && away)
}

pub async fn claim_username(user: &mut User, handle: Option<&str>) -> laravel::Result<()> {
    let Some(handle) = normalize_handle(handle) else {
        return Ok(());
    };
    if user.username.as_deref() == Some(handle.as_str()) {
        return Ok(());
    }

    if let Some(mut other) = User::query()
        .filter(User::username.eq(&handle) & User::id.ne(user.id))
        .first()
        .await?
    {
        let temporary = temporary_username(&handle, other.id).await?;
        update!(other {
            username: Some(temporary)
        })
        .await?;
    }

    update!(user { username: Some(handle) }).await?;

    Ok(())
}

pub async fn assign_intern(user: &User, team_id: i64) -> laravel::Result<()> {
    assign_role(user, team_id, TeamRoleName::Intern).await
}

pub async fn enroll_open_farm(user: &User) -> laravel::Result<()> {
    crate::actions::enrollment::enroll(user).await
}

pub async fn can_see_priority(user: &User) -> laravel::Result<bool> {
    let Some(primary) = primary_team().await? else {
        return Ok(false);
    };

    Ok(matches!(
        live_role(user, primary.id).await?,
        Some(TeamRoleName::Director | TeamRoleName::Member)
    ))
}

pub async fn can_edit_priority(user: &User) -> laravel::Result<bool> {
    let Some(primary) = primary_team().await? else {
        return Ok(false);
    };

    Ok(live_role(user, primary.id).await? == Some(TeamRoleName::Director))
}

fn normalize_handle(handle: Option<&str>) -> Option<String> {
    let handle = handle?.trim().trim_start_matches('@').to_ascii_lowercase();
    if handle.is_empty() || handle.contains('@') {
        None
    } else {
        Some(handle)
    }
}

async fn temporary_username(handle: &str, user_id: u64) -> laravel::Result<String> {
    let mut candidate = format!("{handle}-{user_id}");
    while User::query().filter(User::username.eq(&candidate)).exists().await? {
        candidate = format!("{candidate}-{user_id}");
    }

    Ok(candidate)
}

pub async fn approve_tenant(user: &User, input: NewTenant) -> laravel::Result<Tenant> {
    if !is_admin_director(user).await? {
        laravel::abort!(403);
    }

    let team = Team::query()
        .find(input.team_id)
        .await?
        .ok_or_else(|| laravel::abort(404))?;
    if team.is_closed() {
        return Err(field_error("team_id", "That team is closed."));
    }

    let name = input.name.trim().to_owned();
    let slug = input.slug.trim().to_ascii_lowercase();
    require_text("name", &name, "Enter a display name.")?;
    require_text("slug", &slug, "Enter a short name.")?;
    let domain = normalize_domain(input.domain.as_deref().unwrap_or(""))?;
    let github_repo = normalize_github_repo(input.github_repo.as_deref().unwrap_or(""))?;
    ensure_domain_free(domain.as_deref(), None).await?;
    crate::actions::applications::validate_choice_documents(&input.step_one_choices, &input.step_two_choices)?;

    if Tenant::query()
        .filter(Tenant::team_id.eq(team.id) & Tenant::slug.eq(&slug))
        .exists()
        .await?
    {
        return Err(field_error("slug", "That short name is already in use on this team."));
    }

    create!(Tenant {
        team_id: team.id,
        name,
        slug,
        tenant_type: input.tenant_type,
        domain,
        github_repo,
        step_one_choices: input.step_one_choices,
        step_two_choices: input.step_two_choices,
    })
    .await
}

pub async fn update_tenant(user: &User, mut tenant: Tenant, input: NewTenant) -> laravel::Result<Tenant> {
    if !is_working_director_of(user, tenant.team_id).await? || !tenant.is_open() {
        laravel::abort!(404);
    }

    let name = input.name.trim().to_owned();
    let slug = input.slug.trim().to_ascii_lowercase();
    require_text("name", &name, "Enter a display name.")?;
    require_text("slug", &slug, "Enter a short name.")?;
    let domain = normalize_domain(input.domain.as_deref().unwrap_or(""))?;
    let github_repo = normalize_github_repo(input.github_repo.as_deref().unwrap_or(""))?;
    ensure_domain_free(domain.as_deref(), Some(tenant.id)).await?;
    crate::actions::applications::validate_choice_documents(&input.step_one_choices, &input.step_two_choices)?;

    if slug != tenant.slug
        && Tenant::query()
            .filter(Tenant::team_id.eq(tenant.team_id) & Tenant::slug.eq(&slug))
            .exists()
            .await?
    {
        return Err(field_error("slug", "That short name is already in use on this team."));
    }

    let priority = input.priority.unwrap_or(tenant.priority);
    update!(tenant {
        name: name,
        slug: slug,
        tenant_type: input.tenant_type,
        domain: domain,
        github_repo: github_repo,
        step_one_choices: input.step_one_choices,
        step_two_choices: input.step_two_choices,
        priority: priority,
    })
    .await?;

    Ok(tenant)
}

pub async fn close_tenant(user: &User, mut tenant: Tenant) -> laravel::Result<Tenant> {
    if !is_working_director_of(user, tenant.team_id).await? || !tenant.is_open() {
        laravel::abort!(404);
    }

    update!(tenant {
        deleted_at: laravel::now()
    })
    .await?;
    let teams = Team::query()
        .filter(Team::primary_tenant_id.eq(tenant.id))
        .get()
        .await?;
    for mut team in teams {
        update!(team {
            primary_tenant_id: None::<i64>
        })
        .await?;
    }

    Ok(tenant)
}

pub async fn finish_member_join(
    user: &User,
    tenant: &Tenant,
    tenant_type: TenantType,
    memory: &impl TeamMemory,
) -> laravel::Result<bool> {
    if tenant_type != TenantType::Member || !tenant.is_open() {
        return Ok(false);
    }

    let team = Team::query()
        .find(tenant.team_id)
        .await?
        .ok_or_else(|| laravel::abort(404))?;
    if !team.is_open() {
        return Ok(false);
    }

    let remembered = remembered_team(user, memory).await?;
    place_offered_role(user, team.id, TeamRoleName::Member).await?;
    if remembered.is_none() {
        memory.remember(team.id);
    }

    Ok(true)
}

pub async fn finish_founding_join(
    user: &User,
    tenant: &Tenant,
    tenant_type: TenantType,
    name: String,
    slug: String,
    memory: &impl TeamMemory,
) -> laravel::Result<Option<Team>> {
    if tenant_type != TenantType::Founding || !tenant.is_open() {
        return Ok(None);
    }

    let source_team = Team::query()
        .find(tenant.team_id)
        .await?
        .ok_or_else(|| laravel::abort(404))?;
    if !source_team.is_open() {
        return Ok(None);
    }

    let founder_id = model_id(user)?;
    if let Some(existing) = Team::query()
        .filter(Team::chairman_id.eq(founder_id) & Team::source_tenant_id.eq(tenant.id))
        .first()
        .await?
    {
        return Ok(Some(existing));
    }

    let name = name.trim().to_owned();
    let slug = slug.trim().to_ascii_lowercase();
    require_text("name", &name, "Enter a display name.")?;
    require_text("slug", &slug, "Enter a short name.")?;
    let remembered = remembered_team(user, memory).await?;

    let team = db::transaction(async |_| {
        if Team::query().filter(Team::slug.eq(&slug)).exists().await? {
            return Err(field_error("slug", "That short name is already in use."));
        }

        let team = create!(Team {
            name,
            slug,
            team_type: TeamType::Founded,
            is_primary: false,
            chairman_id: founder_id,
            source_tenant_id: Some(tenant.id),
        })
        .await?;
        assign_role(user, team.id, TeamRoleName::Director).await?;

        Ok(team)
    })
    .await?;

    if remembered.is_none() {
        memory.remember(team.id);
    }

    Ok(Some(team))
}

pub async fn pause_team(user: &User, mut team: Team) -> laravel::Result<Team> {
    if !operator_on_crm(user) {
        laravel::abort!(404);
    }
    if team.is_primary {
        return Err(field_error("team", "The primary team stays available."));
    }
    if team.is_closed() {
        return Err(field_error("team", "A closed team stays closed."));
    }

    update!(team {
        suspended_at: laravel::now()
    })
    .await?;

    Ok(team)
}

pub async fn resume_team(user: &User, mut team: Team) -> laravel::Result<Team> {
    if !operator_on_crm(user) {
        laravel::abort!(404);
    }
    if team.is_primary {
        return Err(field_error("team", "The primary team stays available."));
    }

    update!(team {
        suspended_at: None::<laravel::time::Timestamp>
    })
    .await?;

    Ok(team)
}

pub async fn link_operator(
    provider: &str,
    provider_id: &str,
    verified_email: Option<&str>,
    nickname: Option<&str>,
) -> laravel::Result<Option<User>> {
    let config = laravel::config();
    let tenancy = config.section::<Tenancy>();
    let handle = nickname.unwrap_or("").trim().trim_start_matches('@');
    let email_matches = verified_email.is_some_and(|email| email.eq_ignore_ascii_case(&tenancy.operator_email));
    if !email_matches && !handle.eq_ignore_ascii_case("drewroberts") {
        return Ok(None);
    }

    let Some(mut operator) = User::query()
        .filter(User::email.eq(tenancy.operator_email.to_ascii_lowercase()))
        .first()
        .await?
    else {
        return Ok(None);
    };
    if operator.provider_id.is_none() {
        update!(operator {
            provider: Some(provider.to_owned()),
            provider_id: Some(provider_id.to_owned()),
        })
        .await?;
        return Ok(Some(operator));
    }
    if operator.provider.as_deref() == Some(provider) && operator.provider_id.as_deref() == Some(provider_id) {
        return Ok(Some(operator));
    }
    Ok(None)
}

pub async fn user_for_provider(provider: &str, provider_id: &str) -> laravel::Result<Option<User>> {
    User::query()
        .filter(User::provider.eq(provider) & User::provider_id.eq(provider_id))
        .first()
        .await
}

pub async fn create_user_from_provider(
    provider: &str,
    provider_id: &str,
    email: &str,
    name: String,
) -> laravel::Result<User> {
    if let Some(mut existing) = User::query().filter(User::email.eq(email)).first().await? {
        if existing.provider_id.is_none() {
            update!(existing {
                provider: Some(provider.to_owned()),
                provider_id: Some(provider_id.to_owned()),
                name: name,
                email_verified_at: laravel::now(),
            })
            .await?;
            return Ok(existing);
        }
        if existing.provider.as_deref() == Some(provider) && existing.provider_id.as_deref() == Some(provider_id) {
            return Ok(existing);
        }
        return Err(field_error("email", "That email is already on an account."));
    }

    create!(User {
        name: name,
        email: email.to_owned(),
        password: format!("x-{provider_id}"),
        provider: Some(provider.to_owned()),
        provider_id: Some(provider_id.to_owned()),
        email_verified_at: laravel::now(),
    })
    .await
}

pub async fn create_user_from_invitation(
    invitation: &Invitation,
    provider: &str,
    provider_id: &str,
    name: String,
) -> laravel::Result<User> {
    if let Some(mut existing) = User::query().filter(User::email.eq(&invitation.email)).first().await? {
        if existing.provider_id.is_none() {
            update!(existing {
                provider: Some(provider.to_owned()),
                provider_id: Some(provider_id.to_owned()),
                name: name,
            })
            .await?;
            return Ok(existing);
        }

        if existing.provider.as_deref() == Some(provider) && existing.provider_id.as_deref() == Some(provider_id) {
            return Ok(existing);
        }
    }

    create!(User {
        name,
        email: invitation.email.clone(),
        password: format!("x-{provider_id}-{}", invitation.id),
        provider: Some(provider.to_owned()),
        provider_id: Some(provider_id.to_owned()),
        email_verified_at: laravel::now(),
    })
    .await
}

pub fn is_superadmin(user: &User) -> bool {
    let config = laravel::config();
    let tenancy = config.section::<Tenancy>();
    if let Some(expected) = tenancy.operator_provider_id.as_ref().filter(|value| !value.is_empty()) {
        return user.provider_id.as_deref() == Some(expected.as_str());
    }

    user.email.eq_ignore_ascii_case(&tenancy.operator_email)
}

pub fn operator_on_crm(user: &User) -> bool {
    on_crm() && is_superadmin(user)
}

pub fn on_crm() -> bool {
    laravel::context::get::<bool>("on_crm").unwrap_or(false)
}

pub async fn on_primary(user: &User) -> laravel::Result<bool> {
    let Some(primary) = primary_team().await? else {
        return Ok(false);
    };

    Ok(live_role(user, primary.id).await?.is_some())
}

/// A director of this team may open it from the host that administers it.
pub async fn may_administer_on_host(user: &User, team_id: i64) -> laravel::Result<bool> {
    if live_role(user, team_id).await? != Some(TeamRoleName::Director) {
        return Ok(false);
    }
    if let Some(farm_id) = laravel::context::get::<i64>("farm_team_id") {
        let Some(farm) = Team::query().find(farm_id).await? else {
            return Ok(false);
        };
        let Some(team) = Team::query().find(team_id).await? else {
            return Ok(false);
        };
        return on_farm_roster(user, &farm, &team).await;
    }

    Ok(on_crm())
}

pub async fn can_view_team(user: &User, team: &Team) -> laravel::Result<bool> {
    let Some(role) = live_role(user, team.id).await? else {
        return Ok(false);
    };

    if team.is_closed() {
        return Ok(role == TeamRoleName::Director);
    }

    Ok(team.is_open() && current_working_id() == Some(team.id))
}

pub async fn can_view_working_team(user: &User, team_id: i64) -> laravel::Result<bool> {
    if current_working_id() != Some(team_id) {
        return Ok(false);
    }

    let Some(team) = Team::query().find(team_id).await? else {
        return Ok(false);
    };

    Ok(team.is_open() && live_role(user, team_id).await?.is_some())
}

pub async fn is_working_director(user: &User, team: &Team) -> laravel::Result<bool> {
    Ok(is_working_director_of(user, team.id).await? && team.is_open())
}

pub async fn is_working_director_of(user: &User, team_id: i64) -> laravel::Result<bool> {
    Ok(current_working_id() == Some(team_id) && live_role(user, team_id).await? == Some(TeamRoleName::Director))
}

pub async fn can_invite(user: &User, team_id: i64) -> laravel::Result<bool> {
    is_working_director_of(user, team_id).await
}

pub async fn can_write_records(user: &User, team_id: i64) -> laravel::Result<bool> {
    if current_working_id() != Some(team_id) {
        return Ok(false);
    }

    Ok(matches!(
        live_role(user, team_id).await?,
        Some(TeamRoleName::Director | TeamRoleName::Member)
    ))
}

pub async fn can_view_roster(user: &User, team_id: i64) -> laravel::Result<bool> {
    can_write_records(user, team_id).await
}

pub async fn is_admin_director(user: &User) -> laravel::Result<bool> {
    if !on_crm() {
        return Ok(false);
    }

    let Some(primary) = primary_team().await? else {
        return Ok(false);
    };

    Ok(primary.is_open() && live_role(user, primary.id).await? == Some(TeamRoleName::Director))
}

pub async fn primary_team() -> laravel::Result<Option<Team>> {
    Team::query().filter(Team::is_primary.eq(true)).first().await
}

pub async fn live_role(user: &User, team_id: i64) -> laravel::Result<Option<TeamRoleName>> {
    let name: Option<String> = db::table("model_has_roles")
        .join("roles", col("roles.id").eq(col("model_has_roles.role_id")))
        .filter(
            col("model_has_roles.team_id").eq(team_id)
                & col("model_has_roles.model_id").eq(model_id(user)?)
                & col("model_has_roles.model_type").eq(MODEL_TYPE)
                & col("model_has_roles.deleted_at").is_null(),
        )
        .value("roles.name")
        .await?;

    Ok(name.as_deref().and_then(TeamRoleName::parse))
}

pub async fn roster(team_id: i64) -> laravel::Result<Vec<RosterEntry>> {
    db::table("model_has_roles")
        .join("users", col("users.id").eq(col("model_has_roles.model_id")))
        .join("roles", col("roles.id").eq(col("model_has_roles.role_id")))
        .filter(
            col("model_has_roles.team_id").eq(team_id)
                & col("model_has_roles.model_type").eq(MODEL_TYPE)
                & col("model_has_roles.deleted_at").is_null(),
        )
        .select([
            "users.id as user_id",
            "users.name as name",
            "users.email as email",
            "roles.name as role_name",
        ])
        .order_by(col("users.name").asc())
        .order_by(col("users.id").asc())
        .get()
        .await
}

pub async fn open_teams_for(user: &User) -> laravel::Result<Vec<Team>> {
    let ids: Vec<i64> = db::table("model_has_roles")
        .filter(col("model_id").eq(model_id(user)?) & col("model_type").eq(MODEL_TYPE) & col("deleted_at").is_null())
        .pluck("team_id")
        .await?;
    if ids.is_empty() {
        return Ok(Vec::new());
    }

    Team::query()
        .filter(Team::id.is_in(&ids) & Team::deleted_at.is_null() & Team::suspended_at.is_null())
        .order_by(Team::name.asc())
        .order_by(Team::id.asc())
        .get()
        .await
}

pub async fn pending_notices_for(user: &User) -> laravel::Result<Vec<InvitationNotice>> {
    let invitations = Invitation::query()
        .filter(
            Invitation::email.eq(user.email.to_ascii_lowercase())
                & Invitation::accepted_at.is_null()
                & Invitation::deleted_at.is_null()
                & Invitation::expires_at.gt(laravel::now()),
        )
        .order_by(Invitation::id.asc())
        .get()
        .await?;

    let mut notices = Vec::new();
    for invitation in invitations {
        let Some(team) = Team::query().find(invitation.team_id).await? else {
            continue;
        };
        if team.is_closed() {
            continue;
        }
        notices.push(InvitationNotice {
            id: invitation.id,
            team_name: team.name,
            role_name: invitation.role_name.as_str().to_owned(),
        });
    }

    Ok(notices)
}

pub async fn working_records() -> laravel::Result<Vec<TeamRecord>> {
    TeamRecord::query_for_current()
        .order_by(TeamRecord::id.asc())
        .get()
        .await
}

async fn place_offered_role(user: &User, team_id: i64, role: TeamRoleName) -> laravel::Result<()> {
    if let Some(existing) = live_role(user, team_id).await?
        && matches!(existing, TeamRoleName::Director | TeamRoleName::Member)
    {
        return Ok(());
    }

    assign_role(user, team_id, role).await
}

async fn assign_role(user: &User, team_id: i64, role: TeamRoleName) -> laravel::Result<()> {
    let role_id = role_key(role).await?;
    let model_id = model_id(user)?;
    let now = laravel::now();

    db::transaction(async |_| {
        db::table("model_has_roles")
            .filter(
                col("team_id").eq(team_id)
                    & col("model_id").eq(model_id)
                    & col("model_type").eq(MODEL_TYPE)
                    & col("role_id").ne(role_id)
                    & col("deleted_at").is_null(),
            )
            .update(values! { deleted_at: now })
            .await?;

        let updated = db::table("model_has_roles")
            .filter(
                col("team_id").eq(team_id)
                    & col("role_id").eq(role_id)
                    & col("model_id").eq(model_id)
                    & col("model_type").eq(MODEL_TYPE),
            )
            .update(values! { deleted_at: None::<laravel::time::Timestamp> })
            .await?;
        if updated == 0 {
            db::table("model_has_roles")
                .insert(values! {
                    team_id: team_id,
                    role_id: role_id,
                    model_id: model_id,
                    model_type: MODEL_TYPE,
                    deleted_at: None::<laravel::time::Timestamp>,
                })
                .await?;
        }

        Ok(())
    })
    .await
}

async fn end_membership(user: &User, team_id: i64) -> laravel::Result<()> {
    let model_id = model_id(user)?;

    db::transaction(async |_| {
        if let Some(mut team) = Team::query().find(team_id).await? {
            if team.chairman_id == model_id {
                return Err(field_error("member", "The chairman stays until the chair moves."));
            }
            if team.cmo_id == Some(model_id) {
                update!(team { cmo_id: None::<i64> }).await?;
            }
        }

        if live_role(user, team_id).await? == Some(TeamRoleName::Director) && director_count(team_id).await? < 2_u64 {
            return Err(field_error("member", "The last director stays on the team."));
        }

        db::table("model_has_roles")
            .filter(
                col("team_id").eq(team_id)
                    & col("model_id").eq(model_id)
                    & col("model_type").eq(MODEL_TYPE)
                    & col("deleted_at").is_null(),
            )
            .update(values! { deleted_at: laravel::now() })
            .await?;

        Ok(())
    })
    .await
}

async fn director_count(team_id: i64) -> laravel::Result<u64> {
    let role_id = role_key(TeamRoleName::Director).await?;
    db::table("model_has_roles")
        .filter(
            col("team_id").eq(team_id)
                & col("role_id").eq(role_id)
                & col("model_type").eq(MODEL_TYPE)
                & col("deleted_at").is_null(),
        )
        .count()
        .await
}

async fn role_key(role: TeamRoleName) -> laravel::Result<i64> {
    let guard = guard_name();
    TeamRole::query()
        .filter(TeamRole::name.eq(role.as_str()) & TeamRole::guard_name.eq(&guard) & TeamRole::team_id.is_null())
        .first()
        .await?
        .map(|role| role.id)
        .ok_or_else(|| laravel::Error::msg(format!("The {} role is not seeded.", role.as_str())))
}

async fn remembered_team(user: &User, memory: &impl TeamMemory) -> laravel::Result<Option<i64>> {
    let Some(team_id) = memory.current_team_id() else {
        return Ok(None);
    };
    let Some(team) = Team::query().find(team_id).await? else {
        return Ok(None);
    };
    if team.is_open() && live_role(user, team_id).await?.is_some() {
        Ok(Some(team_id))
    } else {
        Ok(None)
    }
}

async fn ensure_domain_free(domain: Option<&str>, except: Option<i64>) -> laravel::Result<()> {
    let Some(domain) = domain else {
        return Ok(());
    };

    let mut query = Tenant::query().filter(Tenant::domain.eq(domain));
    if let Some(id) = except {
        query = query.filter(Tenant::id.ne(id));
    }
    if query.exists().await? {
        return Err(field_error("domain", "That domain is already in use."));
    }
    let crm = laravel::config().section::<Tenancy>().crm_host.to_ascii_lowercase();
    if domain.eq_ignore_ascii_case(&crm) {
        return Err(field_error("domain", "That domain is the CRM host."));
    }
    if Team::query().filter(Team::admin_host.eq(domain)).exists().await? {
        return Err(field_error("domain", "That domain is an admin host."));
    }

    Ok(())
}

fn normalize_domain(value: &str) -> laravel::Result<Option<String>> {
    bare_domain(value).map_err(field_error_msg("domain"))
}

fn normalize_github_repo(value: &str) -> laravel::Result<Option<String>> {
    crate::support::tenancy::github_repo(value).map_err(field_error_msg("github_repo"))
}

fn current_working_id() -> Option<i64> {
    laravel::context::get("team_id")
}

pub fn model_id(user: &User) -> laravel::Result<i64> {
    i64::try_from(user.id).map_err(|_| laravel::Error::msg("The user id does not fit a role assignment."))
}

fn require_text(field: &str, value: &str, message: &str) -> laravel::Result<()> {
    if value.is_empty() {
        Err(field_error(field, message))
    } else {
        Ok(())
    }
}

pub fn invalid(field: &str, message: &str) -> laravel::Error {
    field_error(field, message)
}

fn field_error(field: &str, message: &str) -> laravel::Error {
    let mut errors = InvalidInput::new();
    errors.add(field, message);
    errors.into()
}

fn field_error_msg(field: &'static str) -> impl Fn(&'static str) -> laravel::Error {
    move |message| field_error(field, message)
}
