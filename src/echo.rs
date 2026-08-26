use rmcp::schemars;
use serde::Deserialize;

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct EchoParams {
    /// The message to echo back
    pub message: String,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct EchoRepeatParams {
    /// The message to repeat
    pub message: String,
    /// Number of times to repeat the message (max 100)
    pub count: u32,
    /// Optional delimiter to place between repeats (defaults to space)
    pub delimiter: Option<String>,
}
