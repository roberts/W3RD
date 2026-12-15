use laravel::auth::Auth;
use laravel::auth::social::{self, Provider};
use laravel::prelude::*;

use crate::actions::tenancy;
use crate::http::handlers::login;
use crate::models::Invitation;

pub async fn redirect(Params(provider): Params<Provider>) -> laravel::Result<Redirect> {
    if provider != "x" {
        laravel::abort!(404);
    }

    social::redirect(provider)
}

pub async fn callback(
    auth: Auth<crate::models::User>,
    session: Session,
    Params(provider): Params<Provider>,
) -> laravel::Result<Redirect> {
    if provider != "x" {
        laravel::abort!(404);
    }

    let profile = match social::user(&provider).await {
        Ok(profile) => profile,
        Err(social::Error::Denied) => return Ok(redirect!(login::show)),
        Err(error) => return Err(error.into()),
    };

    if let Some(user) = tenancy::user_for_provider(provider.as_str(), &profile.id).await? {
        auth.login(&user).await?;
        return Ok(after_login(&session));
    }

    let invitation_id: Option<i64> = session.get("invitation_id");
    if let Some(invitation_id) = invitation_id
        && let Some(invitation) = Invitation::query().find(invitation_id).await?
        && invitation.is_pending()
    {
        let name = profile
            .name
            .clone()
            .or(profile.nickname.clone())
            .unwrap_or_else(|| "Member".to_owned());
        let user = tenancy::create_user_from_invitation(&invitation, provider.as_str(), &profile.id, name).await?;
        auth.login(&user).await?;
        return Ok(redirect!(crate::http::handlers::invitations::show, invitation));
    }

    Ok(redirect!(login::show))
}

fn after_login(session: &Session) -> Redirect {
    if session.get::<i64>("invitation_id").is_some() {
        Redirect::to("/invitations")
    } else {
        redirect!(crate::http::handlers::teams::index)
    }
}
