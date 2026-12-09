use laravel::config::Section;

/// How the HTTP server treats the network in front of it.
#[derive(Debug, Clone, Section)]
pub struct Server {
    /// Proxies allowed to set `X-Forwarded-*` headers. Each entry is an IP address, a network
    /// such as `10.0.0.0/8`, or `*` for whichever proxy called the application. Empty trusts none.
    #[env("TRUSTED_PROXIES", separator = ",")]
    pub trusted_proxies: Vec<String>,
}
