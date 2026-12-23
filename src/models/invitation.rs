use laravel::auth::{Access, policy};
use laravel::db::Builder;
use laravel::model::{Faker, HasMany, IntoCreate, create, factory, model};
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::models::{JoinOffer, TeamRoleName, User};
use crate::support::tenancy::{current_team_id, scope_is_off};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum InvitationRole {
    Member,
    Intern,
}

impl InvitationRole {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Member => "member",
            Self::Intern => "intern",
        }
    }

    pub fn as_team_role(self) -> TeamRoleName {
        match self {
            Self::Member => TeamRoleName::Member,
            Self::Intern => TeamRoleName::Intern,
        }
    }
}

#[model]
pub struct Invitation {
    pub id: i64,
    pub team_id: i64,
    pub email: String,
    pub role_name: InvitationRole,
    pub invited_by: i64,
    pub expires_at: Timestamp,
    pub accepted_at: Option<Timestamp>,
    pub deleted_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
    #[has_many]
    pub join_offers: HasMany<JoinOffer>,
}

impl Invitation {
    pub fn is_pending(&self) -> bool {
        self.accepted_at.is_none() && self.deleted_at.is_none() && !self.expires_at.is_past()
    }

    pub fn query_for_current() -> Builder<Self> {
        let query = Self::query().filter(Self::deleted_at.is_null());
        if scope_is_off() {
            return query;
        }

        match current_team_id() {
            Some(id) => query.filter(Self::team_id.eq(id)),
            None => query.filter(Self::id.eq(-1)),
        }
    }
}

pub struct InvitationPolicy;

#[policy]
impl InvitationPolicy {
    pub async fn view(user: &User, invitation: &Invitation) -> laravel::Result<Access> {
        let invited = invitation.is_pending() && user.email.eq_ignore_ascii_case(&invitation.email);
        Ok(
            if crate::actions::tenancy::can_invite(user, invitation.team_id).await? || invited {
                Access::allow()
            } else {
                Access::deny_as_not_found()
            },
        )
    }

    pub async fn create(user: &User) -> laravel::Result<Access> {
        let Some(team_id) = current_team_id() else {
            return Ok(Access::deny_as_not_found());
        };

        Ok(if crate::actions::tenancy::can_invite(user, team_id).await? {
            Access::allow()
        } else {
            Access::deny("Only a director can invite.")
        })
    }

    pub async fn delete(user: &User, invitation: &Invitation) -> laravel::Result<Access> {
        Ok(
            if crate::actions::tenancy::can_invite(user, invitation.team_id).await? {
                Access::allow()
            } else {
                Access::deny_as_not_found()
            },
        )
    }
}

#[factory(Invitation)]
pub struct InvitationFactory;

impl InvitationFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Invitation> {
        create!(Invitation {
            team_id: 0,
            email: fake.unique().email(),
            role_name: InvitationRole::Member,
            invited_by: 0,
            expires_at: laravel::now().plus(7.days()).timestamp(),
        })
    }

    pub fn intern(self) -> Self {
        self.state(|invitation, _| invitation.role_name(InvitationRole::Intern))
    }
}
