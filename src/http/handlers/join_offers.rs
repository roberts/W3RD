use laravel::prelude::*;
use laravel::view::View;

use crate::actions::applications::{self, PERIOD_ENDED};
use crate::models::{Application, Invitation, JoinOffer, Team, Tenant};
use crate::support::tenancy::TenantType;

pub async fn show(offer: JoinOffer, request: Request) -> laravel::Result<View> {
    render(&request, offer).await
}

pub async fn store(session: Session, offer: JoinOffer, request: Request) -> laravel::Result<Response> {
    if blocked(&offer).await? {
        return Ok(render(&request, offer).await?.into_response());
    }

    session.put("join_offer_id", offer.id);
    Ok(redirect!(crate::http::handlers::social::redirect, "x").into_response())
}

async fn render(request: &Request, offer: JoinOffer) -> laravel::Result<View> {
    let action = request.uri().to_string();
    let details = offer_details(&offer).await?;
    let notice = if !offer.is_live() {
        Some(applications::NEW_APPROVAL)
    } else if blocked(&offer).await? {
        Some(PERIOD_ENDED)
    } else {
        None
    };

    Ok(view("joins.show", data! { offer, action, details, notice }))
}

async fn blocked(offer: &JoinOffer) -> laravel::Result<bool> {
    if let Some(application_id) = offer.application_id {
        let Some(application) = Application::query().find(application_id).await? else {
            return Ok(true);
        };
        let Some(tenant) = Tenant::query().find(application.tenant_id).await? else {
            return Ok(true);
        };
        let Some(team) = Team::query().find(application.team_id).await? else {
            return Ok(true);
        };
        return Ok(!tenant.is_open() || !team.is_open());
    }

    if let Some(invitation_id) = offer.invitation_id {
        let Some(invitation) = Invitation::query().find(invitation_id).await? else {
            return Ok(true);
        };
        let Some(team) = Team::query().find(invitation.team_id).await? else {
            return Ok(true);
        };
        return Ok(team.is_closed());
    }

    Ok(true)
}

async fn offer_details(offer: &JoinOffer) -> laravel::Result<OfferDetails> {
    if let Some(application_id) = offer.application_id {
        let application = Application::query().find(application_id).await?;
        let tenant = match &application {
            Some(application) => Tenant::query().find(application.tenant_id).await?,
            None => None,
        };
        let team = match &application {
            Some(application) => Team::query().find(application.team_id).await?,
            None => None,
        };
        let founding = application
            .as_ref()
            .is_some_and(|application| application.tenant_type_at_approval == Some(TenantType::Founding));
        return Ok(OfferDetails {
            team_name: team.as_ref().map(|team| team.name.clone()).unwrap_or_default(),
            team_slug: team.map(|team| team.slug).unwrap_or_default(),
            tenant_name: tenant.map(|tenant| tenant.name).unwrap_or_default(),
            role_name: String::new(),
            founding,
        });
    }

    if let Some(invitation_id) = offer.invitation_id
        && let Some(invitation) = Invitation::query().find(invitation_id).await?
        && let Some(team) = Team::query().find(invitation.team_id).await?
    {
        return Ok(OfferDetails {
            team_name: team.name,
            team_slug: team.slug,
            tenant_name: String::new(),
            role_name: invitation.role_name.as_str().to_owned(),
            founding: false,
        });
    }

    Ok(OfferDetails::default())
}

#[derive(Clone, Default, serde::Serialize)]
struct OfferDetails {
    team_name: String,
    team_slug: String,
    tenant_name: String,
    role_name: String,
    founding: bool,
}
