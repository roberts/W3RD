use std::collections::HashMap;

use laravel::mail;
use laravel::model::create;
use laravel::prelude::*;

use crate::config::tenancy::Tenancy;
use crate::mail::application_summary::ApplicationSummaryMail;
use crate::models::{Application, ApplicationStatus, ApplicationSummary, Team};

/// Queues the 4:20pm Eastern summary. A run before that minute, or a second run the same day, writes nothing.
pub async fn send_due() -> laravel::Result<()> {
    let now = laravel::now().in_tz("America/New_York")?;
    if now.hour() < 16 || (now.hour() == 16 && now.minute() < 20) {
        return Ok(());
    }

    let today = now.date();
    let end = today.at(16, 20, 0, 0).in_tz("America/New_York")?;
    let start = end.minus(24.hours());
    let rows = Application::query()
        .filter(
            Application::status.eq(ApplicationStatus::Submitted)
                & Application::submitted_at.ge(start.timestamp())
                & Application::submitted_at.lt(end.timestamp()),
        )
        .order_by(Application::id.asc())
        .get()
        .await?;
    let mut by_team: HashMap<i64, Vec<Application>> = HashMap::new();
    for row in rows {
        by_team.entry(row.team_id).or_default().push(row);
    }

    let crm = laravel::config().section::<Tenancy>().crm_host.clone();
    for (team_id, applications) in by_team {
        let Some(team) = Team::query().find(team_id).await? else {
            continue;
        };
        if !team.is_open() {
            continue;
        }
        if ApplicationSummary::query()
            .filter(ApplicationSummary::team_id.eq(team.id) & ApplicationSummary::sent_on.eq(today))
            .exists()
            .await?
        {
            continue;
        }
        let directors: Vec<_> = crate::actions::tenancy::roster(team.id)
            .await?
            .into_iter()
            .filter(|person| person.role_name == "director")
            .collect();
        if directors.is_empty() {
            continue;
        }
        let origin = origin_for(&team, &crm).await?;
        let lines: Vec<String> = applications
            .iter()
            .map(|application| format!("{origin}/admin/applications/{}", application.id))
            .collect();
        for director in &directors {
            mail::to(&director.email)
                .queue(ApplicationSummaryMail {
                    team_name: team.name.clone(),
                    lines: lines.clone(),
                })
                .await?;
        }
        create!(ApplicationSummary {
            team_id: team.id,
            sent_on: today,
        })
        .await?;
    }

    Ok(())
}

async fn origin_for(team: &Team, crm: &str) -> laravel::Result<String> {
    if let Some(host) = &team.admin_host {
        return Ok(format!("https://{host}"));
    }
    if let Some(source) = team.source_team().await?
        && let Some(host) = source.admin_host
    {
        return Ok(format!("https://{host}"));
    }

    Ok(format!("https://{crm}"))
}
