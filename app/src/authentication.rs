use jsonwebtoken::TokenData;
use serde::Deserialize;
use std::{collections::HashMap};

use anyhow::{Ok, Result};
use reqwest;

// TODO: read this from the loaded configuration
const TOKEN_ENDPOINT: &str = "http://localhost:8080/realms/master/protocol/openid-connect/token";

#[derive(Deserialize, Debug)]
pub struct AccessToken {
    pub access_token: String,
}

impl AccessToken {
    pub fn get_claims(&self) -> Result<TokenData<TokenClaims>> {
        // NOTE: The backend will validate the jwt and throw an error if it is invalid
        // We do not need to validate it in the frontend
        let claims: TokenData<TokenClaims> =
            jsonwebtoken::dangerous::insecure_decode(self.access_token.clone())?;
        Ok(claims)
    }
}

#[derive(Deserialize, Debug)]
pub struct TokenClaims {
    pub sub: String,
    pub exp: usize,
    pub preferred_username: String
}

pub async fn authenticate_user(username: String, password: String) -> Result<AccessToken> {
    let mut request_body = HashMap::new();
    request_body.insert("client_id", "terminal-chat");
    request_body.insert("username", &username);
    request_body.insert("password", &password);
    request_body.insert("grant_type", "password");

    let client = reqwest::Client::new();
    let response = client
        .post(TOKEN_ENDPOINT)
        .header("Content-Type", "application/x-www-form-urlencoded")
        .form(&request_body)
        .send()
        .await?;

    let successful_authentication_response = response.error_for_status()?;
    let access_token: AccessToken = successful_authentication_response.json().await?;
    Ok(access_token)
}
