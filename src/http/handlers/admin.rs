use std::collections::HashMap;

use laravel::prelude::*;
use laravel::view::View;
use serde::Serialize;

use crate::actions::tenancy;
use crate::models::{
    Application, ApplicationStatus, Invitation, Project, ProjectStatus, Team, TeamRoleName, Tenant, User,
};
use crate::support::tenancy::current_team_id;

#[derive(Clone, Serialize)]
struct WorkItem {
    key: String,
    title: String,
    team_name: String,
    href: String,
    priority: i32,
    stamp: i64,
    id: i64,
}

pub async fn index(user: Authenticated<User>, session: Session) -> laravel::Result<View> {
    let Some(team_id) = current_team_id() else {
        laravel::abort!(404);
    };
    let working = Team::query().find(team_id).await?.ok_or_else(|| laravel::abort(404))?;
    let primary = tenancy::primary_team().await?;
    let director = tenancy::live_role(&user, working.id).await? == Some(TeamRoleName::Director);
    let dashboard = tenancy::on_crm()
        && primary.as_ref().is_some_and(|team| team.id == working.id)
        && tenancy::live_role(&user, working.id).await? == Some(TeamRoleName::Director);

    let teams = if dashboard {
        Team::query()
            .filter(Team::deleted_at.is_null() & Team::suspended_at.is_null())
            .get()
            .await?
    } else if working.is_open() {
        vec![working.clone()]
    } else {
        Vec::new()
    };
    let team_ids: Vec<i64> = teams.iter().map(|team| team.id).collect();
    let names: HashMap<i64, String> = teams.into_iter().map(|team| (team.id, team.name)).collect();

    let mut items = Vec::new();
    if !team_ids.is_empty() {
        let applications = Application::query()
            .filter(Application::team_id.is_in(&team_ids))
            .with(Application::tenant)
            .get()
            .await?;
        for application in applications {
            let include = matches!(
                application.status,
                ApplicationStatus::Submitted | ApplicationStatus::Shelved
            ) || (application.status == ApplicationStatus::Approved && application.joined_at.is_none());
            if !include {
                continue;
            }
            let priority = application.tenant.priority;
            let stamp = application.submitted_at.unwrap_or(application.created_at);
            items.push(WorkItem {
                key: format!("application:{}", application.id),
                title: application.applicant_name,
                team_name: names.get(&application.team_id).cloned().unwrap_or_default(),
                href: format!("/admin/applications/{}", application.id),
                priority,
                stamp: stamp_of(stamp),
                id: application.id,
            });
        }

        let projects = Project::query()
            .filter(
                Project::team_id.is_in(&team_ids)
                    & Project::status.eq(ProjectStatus::Active)
                    & Project::deleted_at.is_null(),
            )
            .get()
            .await?;
        let tenant_ids: Vec<i64> = projects.iter().filter_map(|project| project.tenant_id).collect();
        let priorities = tenant_priorities(&tenant_ids).await?;
        for project in projects {
            items.push(WorkItem {
                key: format!("project:{}", project.id),
                title: project.name,
                team_name: names.get(&project.team_id).cloned().unwrap_or_default(),
                href: format!("/admin/projects/{}", project.id),
                priority: project
                    .tenant_id
                    .and_then(|id| priorities.get(&id).copied())
                    .unwrap_or(10),
                stamp: stamp_of(project.opened_at),
                id: project.id,
            });
        }

        if director || dashboard {
            let invitations = Invitation::query()
                .filter(
                    Invitation::team_id.is_in(&team_ids)
                        & Invitation::accepted_at.is_null()
                        & Invitation::deleted_at.is_null()
                        & Invitation::expires_at.gt(laravel::now()),
                )
                .get()
                .await?;
            for invitation in invitations {
                items.push(WorkItem {
                    key: format!("invitation:{}", invitation.id),
                    title: invitation.email,
                    team_name: names.get(&invitation.team_id).cloned().unwrap_or_default(),
                    href: format!("/invitations/{}", invitation.id),
                    priority: 10,
                    stamp: stamp_of(invitation.created_at),
                    id: invitation.id,
                });
            }
        }
    }

    if dashboard {
        items.sort_by(|left, right| {
            right
                .priority
                .cmp(&left.priority)
                .then(left.stamp.cmp(&right.stamp))
                .then(left.id.cmp(&right.id))
        });
        tenancy::remember_rendered(&session, &items.iter().map(|item| item.key.clone()).collect::<Vec<_>>());
    } else {
        items.sort_by_key(|item| item.id);
    }

    let application_count = items.iter().filter(|item| item.key.starts_with("application:")).count();
    let project_count = items.iter().filter(|item| item.key.starts_with("project:")).count();
    let invitation_count = items.iter().filter(|item| item.key.starts_with("invitation:")).count();

    Ok(view(
        "admin.index",
        data! { items, application_count, project_count, invitation_count, working },
    ))
}

async fn tenant_priorities(ids: &[i64]) -> laravel::Result<HashMap<i64, i32>> {
    if ids.is_empty() {
        return Ok(HashMap::new());
    }
    let tenants = Tenant::query().filter(Tenant::id.is_in(ids)).get().await?;
    Ok(tenants.into_iter().map(|tenant| (tenant.id, tenant.priority)).collect())
}

fn stamp_of(value: laravel::time::Timestamp) -> i64 {
    value.as_second()
}
