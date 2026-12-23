use laravel::mail::Mailable;

/// Confirms that one application was received. The from-address stays the process default.
#[derive(Mailable)]
#[mail(subject = "We received your application", view = "mail.application-received")]
pub struct ApplicationReceived {
    pub sentence: String,
}
