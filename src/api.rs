use crate::models::GitHubStatusResponse;
use anyhow::Result;

const API_URL: &str = "https://www.githubstatus.com/api/v2/summary.json";

pub async fn fetch_github_status() -> Result<GitHubStatusResponse> {
    let response = reqwest::get(API_URL)
        .await?
        .json::<GitHubStatusResponse>()
        .await?;

    Ok(response)
}
