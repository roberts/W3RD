use laravel::auth::Authenticate;
use laravel::http::middleware::{PreventRequestForgery, ValidateSignature};
use laravel::prelude::*;
use laravel::session::StartSession;

use crate::http::handlers::{
    account, admin, application_approvals, application_declines, application_join_offers, application_shelves,
    applications, apply, current_team, email_verifications, forms, invitation_acceptances, invitations,
    join_offer_completions, join_offers, login, membership_departures, memberships, projects, social, team_records,
    team_suspensions, teams, tenant_approvals, tenants, welcome,
};
use crate::http::middleware::authorize_operator::authorize_operator;
use crate::http::middleware::form_origin::form_origin;
use crate::http::middleware::form_spam::protect_public_form;
use crate::http::middleware::redirect_intern::redirect_intern;
use crate::http::middleware::resolve_team::resolve_team;

pub fn routes(route: &mut Router) {
    route.get("/", welcome::show);
    route.get("/login", login::show);
    route.get("/auth/{provider}/redirect", social::redirect);
    route.get("/auth/{provider}/callback", social::callback);
    route.get("/invitations/{invitation}", invitations::show);
    route
        .get("/apply/email/{email_verification}", email_verifications::show)
        .middleware(ValidateSignature);
    route.middleware(apply::farm_routes).group(|route| {
        route.get("/apply", apply::create);
        route.post("/apply", apply::store);
        route.get("/apply/email", apply::email_form);
        route.post("/apply/email", apply::send_email);
    });
    route
        .get("/join-offers/{join_offer}", join_offers::show)
        .middleware(ValidateSignature);
    route
        .post("/join-offers/{join_offer}", join_offers::store)
        .middleware(ValidateSignature);

    route
        .prefix("/forms")
        .without_middleware::<resolve_team>()
        .without_middleware::<PreventRequestForgery>()
        .without_middleware::<StartSession>()
        .middleware(form_origin)
        .group(|route| {
            route.get("/{domain}", forms::missing_specialty);
            route.options("/{domain}", forms::missing_specialty);
            route.get("/{domain}/{specialty}", forms::show);
            route.options("/{domain}/{specialty}", forms::show);
            route
                .post("/{domain}/{specialty}", forms::store)
                .middleware(protect_public_form);
        });

    route.middleware(Authenticate).group(|route| {
        route.get("/teams", teams::index);
        route.get("/teams/create", teams::create);
        route.post("/teams", teams::store);
        route.get("/teams/{team}", teams::show);
        route.delete("/teams/{team}", teams::destroy);

        route.get("/account", account::show);
        route.patch("/account", account::update);

        route.prefix("/admin").group(|route| {
            route.get("/join-offer-completions", join_offer_completions::show);
            route.post("/join-offer-completions", join_offer_completions::store);
        });

        route.prefix("/admin").middleware(redirect_intern).group(|route| {
            route.get("/", admin::index);
            route.get("/team", teams::edit);
            route.patch("/team", teams::update);
            route.patch("/current-team", current_team::update);

            route.get("/invitations", invitations::index);
            route.post("/invitations", invitations::store);
            route.delete("/invitations/{invitation}", invitations::destroy);
            route.post("/invitation-acceptances/{invitation}", invitation_acceptances::store);

            route.get("/memberships", memberships::index);
            route.patch("/memberships/{user}", memberships::update);
            route.delete("/memberships/{user}", memberships::destroy);
            route.post("/membership-departures", membership_departures::store);

            route.get("/applications", applications::index);
            route.get("/applications/{application}", applications::show);
            route.post("/application-approvals/{application}", application_approvals::store);
            route.post("/application-declines/{application}", application_declines::store);
            route.post("/application-join-offers/{application}", application_join_offers::store);
            route.post("/application-shelves/{application}", application_shelves::store);

            route.get("/projects", projects::index);
            route.get("/projects/create", projects::create);
            route.post("/projects", projects::store);
            route.get("/projects/{project}/edit", projects::edit);
            route.get("/projects/{project}", projects::show);
            route.patch("/projects/{project}", projects::update);
            route.delete("/projects/{project}", projects::destroy);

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
            route.get("/team-records/{team_record}/edit", team_records::edit);
            route.get("/team-records/{team_record}", team_records::show);
            route.patch("/team-records/{team_record}", team_records::update);

            route.middleware(authorize_operator).group(|route| {
                route.get("/teams", team_suspensions::index);
                route.get("/teams/{team}", team_suspensions::show);
                route.post("/teams/{team}/suspension", team_suspensions::store);
                route.delete("/teams/{team}/suspension", team_suspensions::destroy);
            });
        });
    });

    route.fallback(async || laravel::abort(404));
}
