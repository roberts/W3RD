use laravel::prelude::*;
use laravel::view::View;

use crate::actions::tenancy;
use crate::jobs::store_working_note::StoreWorkingNote;
use crate::models::{TeamRecord, TeamRecordPolicy, Tenant, User};
use crate::support::tenancy::current_team_id;

#[laravel::input]
#[validate(authenticated)]
pub struct RecordForm {
    #[validate(required, max_length(255))]
    title: String,
    body: Option<String>,
    tenant_id: Option<i64>,
}

pub async fn index(_user: Authenticated<User>) -> laravel::Result<View> {
    let records = tenancy::working_records().await?;

    Ok(view("team_records.index", data! { records }))
}

pub async fn show(user: Authenticated<User>, record: TeamRecord) -> laravel::Result<View> {
    user.authorize(TeamRecordPolicy::view, &record).await?;

    Ok(view("team_records.show", data! { record }))
}

pub async fn create(user: Authenticated<User>) -> laravel::Result<View> {
    user.authorize(TeamRecordPolicy::create, ()).await?;
    let tenants = current_tenants().await?;

    Ok(view("team_records.create", data! { tenants }))
}

pub async fn store(user: Authenticated<User>, Valid(input): Valid<RecordForm>) -> laravel::Result<Redirect> {
    if current_team_id().is_none() {
        StoreWorkingNote {
            title: input.title,
            tenant_id: input.tenant_id,
        }
        .dispatch()
        .await?;

        return Ok(
            redirect!(crate::http::handlers::teams::index).with("status", "Select a team before keeping a record.")
        );
    }

    user.authorize(TeamRecordPolicy::create, ()).await?;
    StoreWorkingNote {
        title: input.title,
        tenant_id: input.tenant_id,
    }
    .dispatch()
    .await?;

    Ok(redirect!(index).with("status", "Record kept."))
}

pub async fn edit(user: Authenticated<User>, record: TeamRecord) -> laravel::Result<View> {
    user.authorize(TeamRecordPolicy::update, &record).await?;
    let tenants = current_tenants().await?;

    Ok(view("team_records.edit", data! { record, tenants }))
}

pub async fn update(
    user: Authenticated<User>,
    mut record: TeamRecord,
    Valid(input): Valid<RecordForm>,
) -> laravel::Result<Redirect> {
    user.authorize(TeamRecordPolicy::update, &record).await?;
    laravel::model::update!(record {
        title: input.title,
        body: input.body.unwrap_or_default(),
    })
    .await?;

    Ok(redirect!(show, &record).with("status", "Record updated."))
}

async fn current_tenants() -> laravel::Result<Vec<Tenant>> {
    Tenant::query_for_current().order_by(Tenant::name.asc()).get().await
}
