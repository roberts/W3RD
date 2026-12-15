use laravel::prelude::*;
use serde::{Deserialize, Serialize};

/// How an approved application joins. A later project type is not a variant and adds no membership.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum TenantType {
    Member,
    Founding,
}

impl TenantType {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Member => "member",
            Self::Founding => "founding",
        }
    }
}

pub fn guard_name() -> String {
    laravel::config()
        .section::<crate::config::tenancy::Tenancy>()
        .guard_name
        .clone()
}

pub fn current_team_id() -> Option<i64> {
    laravel::context::get("team_id")
}

pub fn scope_is_off() -> bool {
    laravel::context::get::<String>("team_scope").as_deref() == Some("off")
}

/// One bare hostname. An empty value is an unset domain. A `www` name, scheme, path, or port is refused.
pub fn bare_domain(value: &str) -> Result<Option<String>, &'static str> {
    let domain = value.trim().to_ascii_lowercase();
    if domain.is_empty() {
        return Ok(None);
    }

    if domain.contains("://")
        || domain.contains('/')
        || domain.contains(':')
        || domain.contains(' ')
        || domain.starts_with("www.")
        || domain.starts_with('.')
        || domain.ends_with('.')
        || !domain.contains('.')
    {
        return Err("Enter one bare domain, such as drewroberts.com.");
    }

    Ok(Some(domain))
}

pub fn permission_names() -> &'static [&'static str] {
    &[
        "team.view",
        "team.update",
        "team.close",
        "tenant.view",
        "tenant.update",
        "tenant.close",
        "record.create",
        "record.update",
        "membership.view",
        "membership.invite",
        "membership.remove",
        "membership.promote",
        "invitation.view",
        "invitation.revoke",
        "application.view",
        "application.approve",
        "comment.view",
        "comment.create",
        "team.manage",
    ]
}

pub fn permissions_for(role: &str) -> &'static [&'static str] {
    match role {
        "owner" => &[
            "team.view",
            "team.update",
            "team.close",
            "tenant.view",
            "tenant.update",
            "tenant.close",
            "record.create",
            "record.update",
            "membership.view",
            "membership.invite",
            "membership.remove",
            "membership.promote",
            "invitation.view",
            "invitation.revoke",
            "application.view",
            "application.approve",
            "comment.view",
            "comment.create",
        ],
        "member" => &[
            "team.view",
            "tenant.view",
            "record.create",
            "record.update",
            "membership.view",
            "application.view",
            "comment.view",
            "comment.create",
        ],
        "intern" => &[
            "team.view",
            "tenant.view",
            "application.view",
            "comment.view",
            "comment.create",
        ],
        _ => &[],
    }
}
