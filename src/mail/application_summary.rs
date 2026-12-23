use laravel::mail::Mailable;

/// One day's still-submitted applications for the directors of one team.
#[derive(Mailable)]
#[mail(subject = "Applications still in review", view = "mail.application-summary")]
pub struct ApplicationSummaryMail {
    pub team_name: String,
    pub lines: Vec<String>,
}
