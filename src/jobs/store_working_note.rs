use laravel::model::create;
use laravel::queue::{Queueable, job};

use crate::models::TeamRecord;
use crate::support::tenancy::current_team_id;

/// Writes a working record only when the dispatching request had selected a team.
#[derive(Queueable)]
pub struct StoreWorkingNote {
    pub title: String,
    pub tenant_id: Option<i64>,
    pub project_id: Option<i64>,
}

#[job]
impl StoreWorkingNote {
    async fn handle(self) -> laravel::Result<()> {
        let Some(team_id) = current_team_id() else {
            return Ok(());
        };

        create!(TeamRecord {
            team_id,
            tenant_id: self.tenant_id,
            project_id: self.project_id,
            title: self.title,
            body: String::new(),
        })
        .await?;

        Ok(())
    }
}
