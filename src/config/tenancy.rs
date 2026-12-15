use laravel::config::Section;

/// CRM host, operator identity, and the permission guard shared by every team.
#[derive(Debug, Clone, Section)]
pub struct Tenancy {
    /// Host that serves the signed-in CRM. Any other host selects no team.
    #[env("CRM_HOST", default = "localhost")]
    pub crm_host: String,
    /// Email of the prepared operator who owns the primary team.
    #[env("OPERATOR_EMAIL", default = "drew@drewroberts.com")]
    pub operator_email: String,
    /// X provider id for the operator, when the deployment knows it.
    #[env("OPERATOR_PROVIDER_ID")]
    pub operator_provider_id: Option<String>,
    /// Permission namespace. This is not the session guard.
    #[env("PERMISSION_GUARD", default = "web")]
    pub guard_name: String,
}
