use std::collections::HashMap;

use anyhow::Result;
use serde::Deserialize;

const INTROSPECT_ENDPOINT: &str =
    "http://localhost:8080/realms/master/protocol/openid-connect/token/introspect";

#[derive(Deserialize, Debug)]
pub struct TokenClaims {
    pub sub: String,
    pub preferred_username: String,
}

pub async fn introspect_token(token: String) -> Result<TokenClaims> {
    let mut request_body = HashMap::new();
    request_body.insert("client_id", "terminal-chat-backend");
    request_body.insert("client_secret", "l58dlTv7eUIezR2LUsK0BUaBgZqvqk3w");
    request_body.insert("token", &token);

    let client = reqwest::Client::new();
    let response = client
        .post(INTROSPECT_ENDPOINT)
        .header("Content-Type", "application/x-www-form-urlencoded")
        .form(&request_body)
        .send()
        .await?;

    let introspected_token = response.error_for_status()?;
    Ok(introspected_token.json().await?)
}
