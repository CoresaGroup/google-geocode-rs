#[derive(Debug, thiserror::Error)]
pub enum GeoError {
    #[error("HTTP request failed: {0}")]
    Http(#[from] reqwest::Error),

    #[error("Google API error: {status} — {message}")]
    Api { status: String, message: String },

    #[error("No results found for query")]
    NoResults,

    #[error("Invalid input: {0}")]
    InvalidInput(String),
}
