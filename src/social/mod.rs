use laravel::auth::social::{self, Driver, Profile, Tokens};
use laravel::http::client;
use serde_json::Value;

/// X OAuth 2.0. The profile id is the stable provider id. Email from X is not an account key.
pub struct X;

impl Driver for X {
    fn authorize_url(&self) -> String {
        "https://twitter.com/i/oauth2/authorize".to_owned()
    }

    fn token_url(&self) -> String {
        "https://api.x.com/2/oauth2/token".to_owned()
    }

    fn scopes(&self) -> &[&str] {
        &["users.read", "tweet.read", "offline.access"]
    }

    async fn user(&self, tokens: &Tokens<'_>) -> Result<Profile, social::Error> {
        let body: Value = client::get("https://api.x.com/2/users/me")
            .query([("user.fields", "id,name,username")])
            .token(tokens.access_token())
            .ensure_successful()
            .await
            .and_then(|response| response.json())
            .map_err(|error| social::Error::Provider(error.to_string()))?;

        let data = body.get("data").unwrap_or(&body);
        let id = data
            .get("id")
            .and_then(|value| value.as_str())
            .unwrap_or_default()
            .to_owned();

        Ok(Profile {
            id,
            name: data.get("name").and_then(|value| value.as_str()).map(str::to_owned),
            nickname: data.get("username").and_then(|value| value.as_str()).map(str::to_owned),
            email: None,
            avatar: None,
            raw: body,
        })
    }
}
