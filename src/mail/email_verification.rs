use laravel::mail::Mailable;

/// One signed link that proves an email before a user row exists.
#[derive(Mailable)]
#[mail(subject = "Confirm your email", view = "mail.email-verification")]
pub struct EmailVerificationMail {
    pub verify_url: String,
}
