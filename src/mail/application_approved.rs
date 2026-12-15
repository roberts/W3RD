use laravel::mail::Mailable;

/// Names one team and one tenant, and carries that application's join link.
#[derive(Mailable)]
#[mail(subject = "Your application to {team_name} was approved")]
pub struct ApplicationApproved {
    pub team_name: String,
    pub tenant_name: String,
    pub join_url: String,
}
