//! Thin recognize tool: pull structured fields out of messy text without an LLM.
//!
//! Agents call `extract_fields` so they do not re-parse dates, amounts, emails or UUIDs
//! inside the model context.

pub mod extract;
pub mod sensitivity;
pub mod server;

pub use extract::{Extracted, extract_fields};
pub use sensitivity::Level as SensitivityLevel;
pub use server::RecognizeServer;
