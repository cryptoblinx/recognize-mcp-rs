//! MCP server: one read-only tool, `extract_fields`.

use rmcp::{
    Json, ServerHandler,
    handler::server::{router::tool::ToolRouter, wrapper::Parameters},
    model::{Implementation, ServerCapabilities, ServerConfig},
    schemars::{self, JsonSchema},
    tool, tool_handler, tool_router,
};
use serde::{Deserialize, Serialize};

use crate::extract::{self, Extracted};

pub const INSTRUCTIONS: &str = "Extract emails, UUIDs, calendar dates and money-like amounts from \
plain text. No network calls and no LLM. Prefer this over asking the model to re-parse the same \
string. Input is capped; output is a small JSON object.";

#[derive(Debug, Deserialize, JsonSchema)]
pub struct ExtractArgs {
    /// Messy text to scan (emails, UUIDs, dates, amounts). Max 8000 characters.
    pub text: String,
}

#[derive(Debug, Serialize, JsonSchema)]
pub struct ExtractOutput {
    pub emails: Vec<String>,
    pub uuids: Vec<String>,
    pub dates: Vec<String>,
    pub amounts: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub note: Option<String>,
}

#[derive(Clone)]
pub struct RecognizeServer {
    tool_router: ToolRouter<Self>,
}

#[tool_router]
impl RecognizeServer {
    pub fn new() -> Self {
        Self {
            tool_router: Self::tool_router(),
        }
    }

    #[tool(
        description = "Extract emails, UUIDs, dates (YYYY-MM-DD or D/M/YYYY) and money-like amounts from text. Returns small lists only. No LLM.",
        annotations(title = "Extract fields", read_only_hint = true, open_world_hint = false)
    )]
    async fn extract_fields(
        &self,
        Parameters(args): Parameters<ExtractArgs>,
    ) -> Result<Json<ExtractOutput>, String> {
        if args.text.trim().is_empty() {
            return Err("text must not be empty".into());
        }
        let ceiling = crate::sensitivity::Level::from_env()?;
        let Extracted {
            emails,
            uuids,
            dates,
            amounts,
            note,
        } = crate::sensitivity::apply_ceiling(extract::extract_fields(&args.text), ceiling);
        // Audit: no args/bodies — only tool, allow, ceiling, counts.
        tracing::info!(
            tool = "extract_fields",
            allow = true,
            ceiling = %ceiling,
            emails = emails.len(),
            uuids = uuids.len(),
            dates = dates.len(),
            amounts = amounts.len(),
            "extract_fields"
        );
        Ok(Json(ExtractOutput {
            emails,
            uuids,
            dates,
            amounts,
            note,
        }))
    }
}

impl Default for RecognizeServer {
    fn default() -> Self {
        Self::new()
    }
}

#[tool_handler(router = self.tool_router)]
impl ServerHandler for RecognizeServer {
    fn get_info(&self) -> ServerConfig {
        ServerConfig::new(ServerCapabilities::builder().enable_tools().build())
            .with_server_info(Implementation::new(
                env!("CARGO_PKG_NAME"),
                env!("CARGO_PKG_VERSION"),
            ))
            .with_instructions(INSTRUCTIONS)
    }
}
