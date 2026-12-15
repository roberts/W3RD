use laravel::auth::Auth;
use laravel::http::{Next, middleware};
use laravel::prelude::*;

use crate::actions::tenancy::{self, open_teams_for, pending_notices_for};
use crate::config::tenancy::Tenancy;
use crate::models::{Team, User};

#[middleware]
pub async fn resolve_team(auth: Auth<User>, request: Request, next: Next) -> laravel::Result<Response> {
    let config = laravel::config();
    let tenancy = config.section::<Tenancy>();
    let on_crm = request.host().eq_ignore_ascii_case(&tenancy.crm_host);
    laravel::context::add("on_crm", on_crm);
    laravel::view::share("team_name", String::new());
    laravel::view::share("team_slug", String::new());
    laravel::view::share("role_name", String::new());
    laravel::view::share("open_teams", Vec::<Team>::new());
    laravel::view::share("pending_invitations", Vec::<tenancy::InvitationNotice>::new());
    laravel::view::share("signed_in", false);
    laravel::view::share("show_team_nav", false);
    laravel::view::share("is_operator", false);
    laravel::view::share("is_admin_owner", false);

    if !Team::query().exists().await? {
        laravel::context::add("team_scope", "off");
        return Ok(next.run(request).await);
    }

    laravel::context::add("team_scope", "enforce");
    let user = auth.user().await?;
    let Some(user) = user else {
        return Ok(next.run(request).await);
    };

    laravel::view::share("signed_in", true);
    if !on_crm {
        return Ok(next.run(request).await);
    }

    laravel::view::share("show_team_nav", true);
    laravel::view::share("is_operator", tenancy::operator_on_crm(&user));
    laravel::view::share("is_admin_owner", tenancy::is_admin_owner(&user).await?);

    let session = request.session()?;
    let mut team_id: Option<i64> = session.get("current_team_id");
    if let Some(id) = team_id
        && !membership_is_open(&user, id).await?
    {
        team_id = None;
    }

    let open = open_teams_for(&user).await?;
    if team_id.is_none() && open.len() == 1 {
        team_id = Some(open[0].id);
        session.put("current_team_id", open[0].id);
    }

    if let Some(id) = team_id {
        laravel::context::add("team_id", id);
        if let Some(team) = open.iter().find(|team| team.id == id) {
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

async fn membership_is_open(user: &User, team_id: i64) -> laravel::Result<bool> {
    let Some(team) = Team::query().find(team_id).await? else {
        return Ok(false);
    };

    Ok(team.is_open() && tenancy::live_role(user, team_id).await?.is_some())
}
