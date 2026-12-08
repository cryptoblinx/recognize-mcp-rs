//! Pure extractors with hard input/output caps.

use regex::Regex;
use serde::Serialize;
use std::sync::LazyLock;

/// Max characters of input text the tool will read.
pub const MAX_INPUT_CHARS: usize = 8_000;
/// Max JSON characters in the tool response.
pub const MAX_OUTPUT_CHARS: usize = 8_000;
/// Cap how many hits per category we return.
pub const MAX_HITS: usize = 20;

static EMAIL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?i)\b[a-z0-9._%+\-]+@[a-z0-9.\-]+\.[a-z]{2,}\b").expect("email")
});
static UUID: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r"(?i)\b[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}\b",
    )
    .expect("uuid")
});
static ISO_DATE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"\b(?:\d{4}-\d{2}-\d{2}|\d{1,2}/\d{1,2}/\d{4})\b").expect("date")
});
static MONEY: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r"(?i)(?:€|eur|usd|\$)\s?\d{1,3}(?:[.,]\d{3})*(?:[.,]\d{1,2})?|\b\d{1,3}(?:[.,]\d{3})*(?:[.,]\d{1,2})?\s?(?:€|eur|usd)\b",
    )
    .expect("money")
});

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct Extracted {
    pub emails: Vec<String>,
    pub uuids: Vec<String>,
    pub dates: Vec<String>,
    pub amounts: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub note: Option<String>,
}

fn take_unique(re: &Regex, text: &str, max: usize) -> Vec<String> {
    let mut out = Vec::new();
    for m in re.find_iter(text) {
        let s = m.as_str().to_owned();
        if !out.iter().any(|x| x == &s) {
            out.push(s);
        }
        if out.len() >= max {
            break;
        }
    }
    out
}

/// Extract emails, UUIDs, dates and money-like amounts. Truncates long input.
pub fn extract_fields(text: &str) -> Extracted {
    let mut note = None;
    let slice = match text.char_indices().nth(MAX_INPUT_CHARS) {
        None => text,
        Some((end, _)) => {
            note = Some(format!(
                "input truncated to {MAX_INPUT_CHARS} characters before extract"
            ));
            &text[..end]
        }
    };
    let mut out = Extracted {
        emails: take_unique(&EMAIL, slice, MAX_HITS),
        uuids: take_unique(&UUID, slice, MAX_HITS),
        dates: take_unique(&ISO_DATE, slice, MAX_HITS),
        amounts: take_unique(&MONEY, slice, MAX_HITS),
        note,
    };
    // Soft output budget: drop trailing hits if JSON is huge (rare with MAX_HITS).
    while serde_json::to_string(&out).map(|s| s.len()).unwrap_or(0) > MAX_OUTPUT_CHARS {
        let trimmed = out.emails.pop().is_some()
            || out.uuids.pop().is_some()
            || out.dates.pop().is_some()
            || out.amounts.pop().is_some();
        if !trimmed {
            break;
        }
        out.note = Some(format!(
            "output trimmed to stay under {MAX_OUTPUT_CHARS} characters"
        ));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_common_shapes() {
        let text = "Pay jane@acme.com €1.250,50 by 2026-03-01; id 8d6e1f0a-4a57-4c3b-9f0e-2b1c3d4e5f60";
        let e = extract_fields(text);
        assert_eq!(e.emails, vec!["jane@acme.com"]);
        assert_eq!(e.dates, vec!["2026-03-01"]);
        assert!(e.amounts.iter().any(|a| a.contains("1.250") || a.contains("€")));
        assert_eq!(
            e.uuids,
            vec!["8d6e1f0a-4a57-4c3b-9f0e-2b1c3d4e5f60".to_owned()]
        );
        assert!(e.note.is_none());
    }

    #[test]
    fn truncates_huge_input() {
        let text = format!("x{} end@x.com", "a".repeat(MAX_INPUT_CHARS + 50));
        let e = extract_fields(&text);
        assert!(e.note.as_deref().unwrap_or("").contains("truncated"));
    }
}
