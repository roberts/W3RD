use laravel::model::{Faker, IntoCreate, create, factory, model};
use laravel::prelude::*;
use laravel::time::Timestamp;

#[model]
pub struct EmailVerification {
    pub id: i64,
    pub provider: String,
    pub provider_id: String,
    pub name: String,
    pub email: String,
    pub expires_at: Timestamp,
    pub consumed_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

impl EmailVerification {
    pub fn is_open(&self) -> bool {
        self.consumed_at.is_none() && self.expires_at > laravel::now().timestamp()
    }
}

#[factory(EmailVerification)]
pub struct EmailVerificationFactory;

impl EmailVerificationFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<EmailVerification> {
        create!(EmailVerification {
            provider: "x".to_owned(),
            provider_id: fake.unique().email(),
            name: fake.name(),
            email: fake.unique().email(),
            expires_at: laravel::now().plus(24.hours()).timestamp(),
        })
    }

    pub fn consumed(self) -> Self {
        self.state(|verification, _| verification.consumed_at(laravel::now()))
    }
}
