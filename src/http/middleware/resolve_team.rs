use laravel::auth::Auth;
use laravel::http::{Next, middleware};
use laravel::prelude::*;

use crate::actions::tenancy::{self, open_teams_for, pending_notices_for};
use crate::config::tenancy::Tenancy;
use crate::models::{Team, User};

#[middleware]
pub async fn resolve_team(auth: Auth<User>, request: Request, next: Next) -> laravel::Result<Response> {
    let config = laravel::config();
    let tenancy_config = config.section::<Tenancy>();
    let host = request.host().to_ascii_lowercase();
    let on_crm = host.eq_ignore_ascii_case(&tenancy_config.crm_host);
    laravel::context::add("on_crm", on_crm);
    laravel::view::share("team_name", String::new());
    laravel::view::share("team_slug", String::new());
    laravel::view::share("role_name", String::new());
    laravel::view::share("open_teams", Vec::<Team>::new());
    laravel::view::share("pending_invitations", Vec::<tenancy::InvitationNotice>::new());
    laravel::view::share("signed_in", false);
    laravel::view::share("show_team_nav", false);
    laravel::view::share("is_operator", false);
    laravel::view::share("is_admin_director", false);
    laravel::view::share("login_blurb", String::new());

    if !Team::query().exists().await? {
        laravel::context::add("team_scope", "off");
        return Ok(next.run(request).await);
    }

    laravel::context::add("team_scope", "enforce");
    let farm = if on_crm {
        None
    } else {
        Team::query().filter(Team::admin_host.eq(&host)).first().await?
    };
    if let Some(farm) = &farm {
        laravel::context::add("farm_team_id", farm.id);
    }

    let user = auth.user().await?;
    let Some(user) = user else {
        return Ok(next.run(request).await);
    };

    laravel::view::share("signed_in", true);
    if !on_crm && farm.is_none() {
        return Ok(next.run(request).await);
    }

    laravel::view::share("show_team_nav", true);
    laravel::view::share("is_operator", tenancy::operator_on_crm(&user));
    laravel::view::share("is_admin_director", tenancy::is_admin_director(&user).await?);

    let session = request.session()?;
    let mut team_id: Option<i64> = session.get("current_team_id");
    if let Some(id) = team_id
        && !selection_is_open(&user, id, on_crm, farm.as_ref()).await?
    {
        team_id = None;
    }

    let open = visible_teams(&user, on_crm, farm.as_ref()).await?;
    if team_id.is_none()
        && let Some(farm) = farm.as_ref()
        && !farm.is_open()
        && tenancy::live_role(&user, farm.id).await?.is_some()
    {
        team_id = Some(farm.id);
        session.put("current_team_id", farm.id);
    }
    if team_id.is_none() && open.len() == 1 {
        team_id = Some(open[0].id);
        session.put("current_team_id", open[0].id);
    }

    if let Some(id) = team_id {
        laravel::context::add("team_id", id);
        let named = if let Some(team) = open.iter().find(|team| team.id == id) {
            Some(team.clone())
        } else {
            Team::query().find(id).await?
        };
        if let Some(team) = named {
            laravel::view::share("team_name", team.name.clone());
            laravel::view::share("team_slug", team.slug.clone());
        }
        if let Some(role) = tenancy::live_role(&user, id).await? {
            laravel::view::share("role_name", role.as_str().to_owned());
        }
    } else {
        laravel::view::share("pending_invitations", pending_notices_for(&user).await?);
    }

    laravel::view::share("open_teams", open);

    Ok(next.run(request).await)
}

async fn selection_is_open(user: &User, team_id: i64, on_crm: bool, farm: Option<&Team>) -> laravel::Result<bool> {
    let Some(team) = Team::query().find(team_id).await? else {
        return Ok(false);
    };
    if let Some(farm) = farm {
        if team.id == farm.id && tenancy::live_role(user, team.id).await?.is_some() {
            return Ok(true);
        }
        if !team.is_open() {
            return Ok(false);
        }
        return tenancy::on_farm_roster(user, farm, &team).await;
    }
    if !team.is_open() {
        return Ok(false);
    }
    if on_crm && tenancy::is_superadmin(user) {
        return Ok(true);
    }

    Ok(tenancy::live_role(user, team_id).await?.is_some())
}

async fn visible_teams(user: &User, on_crm: bool, farm: Option<&Team>) -> laravel::Result<Vec<Team>> {
    if let Some(farm) = farm {
        return tenancy::farm_switch_list(user, farm).await;
    }
    if on_crm && tenancy::is_superadmin(user) {
        return Team::query()
            .filter(Team::deleted_at.is_null() & Team::suspended_at.is_null())
            .order_by(Team::name.asc())
            .order_by(Team::id.asc())
            .get()
            .await;
    }

    open_teams_for(user).await
}
