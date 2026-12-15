use laravel::auth::{Access, policy};
use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::prelude::*;
use laravel::time::Timestamp;

use crate::models::{Application, Invitation, User};

#[model]
pub struct JoinOffer {
    pub id: i64,
    pub application_id: Option<i64>,
    pub invitation_id: Option<i64>,
    pub expires_at: Timestamp,
    pub replaced_at: Option<Timestamp>,
    pub consumed_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
    #[belongs_to]
    pub application: BelongsTo<Option<Application>>,
    #[belongs_to]
    pub invitation: BelongsTo<Option<Invitation>>,
}

impl JoinOffer {
    pub fn is_live(&self) -> bool {
        self.replaced_at.is_none() && self.consumed_at.is_none() && !self.expires_at.is_past()
    }
}

pub struct JoinOfferPolicy;

#[policy]
impl JoinOfferPolicy {
    pub async fn view(_user: &User, _offer: &JoinOffer) -> laravel::Result<Access> {
        Ok(Access::deny_as_not_found())
    }
}

#[factory(JoinOffer)]
pub struct JoinOfferFactory;

impl JoinOfferFactory {
    fn definition(_fake: &mut Faker) -> impl IntoCreate<JoinOffer> {
        create!(JoinOffer {
            application_id: Some(0),
            expires_at: laravel::now().plus(7.days()),
        })
    }

    pub fn for_invitation(self, invitation_id: i64) -> Self {
        self.state(move |offer, _| offer.application_id(None::<i64>).invitation_id(Some(invitation_id)))
    }
}
