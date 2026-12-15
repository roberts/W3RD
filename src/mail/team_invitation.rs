use laravel::mail::Mailable;

/// Names the inviting team and the inviter. The message has no other team's name.
#[derive(Mailable)]
#[mail(subject = "{inviter_name} invited you to {team_name}")]
pub struct TeamInvitation {
    pub team_name: String,
    pub inviter_name: String,
    pub join_url: String,
}
