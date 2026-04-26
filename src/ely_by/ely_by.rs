use url::Url;
use uuid::Uuid;

pub fn build_ely_auth_url(client_id: &str, redirect_uri: &str) -> anyhow::Result<(String, String)> {
    let state = Uuid::new_v4().to_string();

    let mut url = Url::parse("https://account.ely.by/oauth2/v1")?;
    url.query_pairs_mut()
        .append_pair("client_id", client_id)
        .append_pair("redirect_uri", redirect_uri)
        .append_pair("response_type", "code")
        .append_pair(
            "scope",
            "account_info offline_access minecraft_server_session",
        )
        .append_pair("state", &state);

    Ok((url.to_string(), state))
}

// ------------

use serde::Deserialize;

#[derive(Debug, Deserialize)]
pub struct ElyTokenResponse {
    pub access_token: String,
    pub refresh_token: Option<String>,
    pub token_type: String,
    pub expires_in: u64,
}

pub async fn exchange_code_for_token(
    client_id: &str,
    client_secret: &str,
    redirect_uri: &str,
    code: &str,
) -> anyhow::Result<ElyTokenResponse> {
    let client = reqwest::Client::new();

    let params = [
        ("client_id", client_id),
        ("client_secret", client_secret),
        ("redirect_uri", redirect_uri),
        ("grant_type", "authorization_code"),
        ("code", code),
    ];

    let response = client
        .post("https://account.ely.by/api/oauth2/v1/token")
        .form(&params)
        .send()
        .await?;

    if !response.status().is_success() {
        let status = response.status();
        let body = response.text().await.unwrap_or_default();
        anyhow::bail!("Ely.by token exchange failed: {status}: {body}");
    }

    Ok(response.json::<ElyTokenResponse>().await?)
}

// ----------

#[derive(Debug, Deserialize)]
pub struct ElyAccountInfo {
    pub id: u64,
    pub uuid: String,
    pub username: String,
    pub registeredAt: Option<u64>,
    pub profileLink: Option<String>,
    pub preferredLanguage: Option<String>,
    pub email: Option<String>,
}

pub async fn get_ely_account_info(access_token: &str) -> anyhow::Result<ElyAccountInfo> {
    let client = reqwest::Client::new();

    let response = client
        .get("https://account.ely.by/api/account/v1/info")
        .bearer_auth(access_token)
        .send()
        .await?;

    if !response.status().is_success() {
        let status = response.status();
        let body = response.text().await.unwrap_or_default();
        anyhow::bail!("Ely.by account info failed: {status}: {body}");
    }

    Ok(response.json::<ElyAccountInfo>().await?)
}

// ---------

pub async fn refresh_ely_token(
    client_id: &str,
    client_secret: &str,
    refresh_token: &str,
) -> anyhow::Result<ElyTokenResponse> {
    let client = reqwest::Client::new();

    let params = [
        ("client_id", client_id),
        ("client_secret", client_secret),
        (
            "scope",
            "account_info offline_access minecraft_server_session",
        ),
        ("refresh_token", refresh_token),
        ("grant_type", "refresh_token"),
    ];

    let response = client
        .post("https://account.ely.by/api/oauth2/v1/token")
        .form(&params)
        .send()
        .await?;

    if !response.status().is_success() {
        let status = response.status();
        let body = response.text().await.unwrap_or_default();
        anyhow::bail!("Ely.by token refresh failed: {status}: {body}");
    }

    Ok(response.json::<ElyTokenResponse>().await?)
}

// ---------

pub fn uuid_without_dashes(uuid: &str) -> String {
    uuid.replace('-', "")
}
