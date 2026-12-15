use laravel::auth::{Authenticate, RedirectIfAuthenticated};
use laravel::prelude::*;

use crate::http::handlers::{
    current_team, invitation_acceptances, invitations, login, membership_departures, memberships, social, team_records,
    team_suspensions, teams, tenant_approvals, tenants, welcome,
};
use crate::http::middleware::authorize_operator::authorize_operator;

pub fn routes(route: &mut Router) {
    route.get("/", welcome::show);
    route.middleware(RedirectIfAuthenticated).group(|route| {
        route.get("/login", login::show);
    });
    route.get("/auth/{provider}/redirect", social::redirect);
    route.get("/auth/{provider}/callback", social::callback);
    route.get("/invitations/{invitation}", invitations::show);

    route.middleware(Authenticate).group(|route| {
        route.get("/teams", teams::index);
        route.get("/teams/create", teams::create);
        route.post("/teams", teams::store);
        route.get("/teams/{team}/edit", teams::edit);
        route.get("/teams/{team}", teams::show);
        route.patch("/teams/{team}", teams::update);
        route.delete("/teams/{team}", teams::destroy);
        route.patch("/current-team", current_team::update);

        route.get("/invitations", invitations::index);
        route.post("/invitations", invitations::store);
        route.delete("/invitations/{invitation}", invitations::destroy);
        route.post("/invitation-acceptances/{invitation}", invitation_acceptances::store);

        route.get("/memberships", memberships::index);
        route.patch("/memberships/{user}", memberships::update);
        route.delete("/memberships/{user}", memberships::destroy);
        route.post("/membership-departures", membership_departures::store);

        route.get("/tenants", tenants::index);
        route.get("/tenants/{tenant}/edit", tenants::edit);
        route.get("/tenants/{tenant}", tenants::show);
        route.patch("/tenants/{tenant}", tenants::update);
        route.delete("/tenants/{tenant}", tenants::destroy);
        route.get("/tenant-approvals/create", tenant_approvals::create);
        route.post("/tenant-approvals", tenant_approvals::store);

        route.get("/team-records", team_records::index);
        route.get("/team-records/create", team_records::create);
        route.post("/team-records", team_records::store);
        route.get("/team-records/{record}/edit", team_records::edit);
        route.get("/team-records/{record}", team_records::show);
        route.patch("/team-records/{record}", team_records::update);

        route.middleware(authorize_operator).group(|route| {
            route.get("/admin/teams", team_suspensions::index);
            route.get("/admin/teams/{team}", team_suspensions::show);
            route.post("/admin/teams/{team}/suspension", team_suspensions::store);
            route.delete("/admin/teams/{team}/suspension", team_suspensions::destroy);
        });
    });

    route.fallback(async || laravel::abort(404));
}
