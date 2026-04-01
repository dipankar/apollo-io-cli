use std::env;

pub const BASE_URL: &str = "https://api.apollo.io/api/v1";
pub const ENV_API_KEY: &str = "APOLLO_API_KEY";

pub fn get_api_key() -> Result<String, String> {
    env::var(ENV_API_KEY).map_err(|_| {
        format!(
            "Missing API key. Set the {} environment variable.",
            ENV_API_KEY
        )
    })
}
