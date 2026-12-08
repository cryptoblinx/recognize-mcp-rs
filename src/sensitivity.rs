//! Agent Raft sensitivity ceiling — withhold fields above the host max.

use std::fmt;

/// How sensitive a returned field class is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Level {
    Public = 0,
    Internal = 1,
    Restricted = 2,
}

impl Level {
    pub fn parse(raw: &str) -> Result<Self, String> {
        match raw.trim().to_ascii_lowercase().as_str() {
            "public" => Ok(Self::Public),
            "internal" => Ok(Self::Internal),
            "restricted" => Ok(Self::Restricted),
            other => Err(format!(
                "RAFT_SENSITIVITY_CEILING must be public|internal|restricted (got {other})"
            )),
        }
    }

    /// Host ceiling from the environment. Default: internal.
    pub fn from_env() -> Result<Self, String> {
        match std::env::var("RAFT_SENSITIVITY_CEILING") {
            Ok(v) if !v.trim().is_empty() => Self::parse(&v),
            _ => Ok(Self::Internal),
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Public => "public",
            Self::Internal => "internal",
            Self::Restricted => "restricted",
        }
    }
}

impl fmt::Display for Level {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// Field classes in extract_fields and their sensitivity.
pub fn emails() -> Level {
    Level::Internal
}
pub fn amounts() -> Level {
    Level::Internal
}
pub fn uuids() -> Level {
    Level::Public
}
pub fn dates() -> Level {
    Level::Public
}

pub fn allowed(ceiling: Level, field: Level) -> bool {
    field <= ceiling
}

/// Drop categories above the ceiling; append a short note when anything was withheld.
pub fn apply_ceiling(mut out: crate::extract::Extracted, ceiling: Level) -> crate::extract::Extracted {
    let mut withheld = Vec::new();
    if !allowed(ceiling, emails()) {
        if !out.emails.is_empty() {
            withheld.push("emails");
        }
        out.emails.clear();
    }
    if !allowed(ceiling, amounts()) {
        if !out.amounts.is_empty() {
            withheld.push("amounts");
        }
        out.amounts.clear();
    }
    if !allowed(ceiling, uuids()) {
        if !out.uuids.is_empty() {
            withheld.push("uuids");
        }
        out.uuids.clear();
    }
    if !allowed(ceiling, dates()) {
        if !out.dates.is_empty() {
            withheld.push("dates");
        }
        out.dates.clear();
    }
    if !withheld.is_empty() {
        let msg = format!(
            "withheld {} (RAFT_SENSITIVITY_CEILING={ceiling})",
            withheld.join(", ")
        );
        out.note = Some(match out.note {
            Some(prev) => format!("{prev}; {msg}"),
            None => msg,
        });
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn public_blocks_internal_fields() {
        let c = Level::Public;
        assert!(allowed(c, dates()));
        assert!(allowed(c, uuids()));
        assert!(!allowed(c, emails()));
        assert!(!allowed(c, amounts()));
    }

    #[test]
    fn parses_ceiling() {
        assert_eq!(Level::parse("PUBLIC").unwrap(), Level::Public);
        assert!(Level::parse("nope").is_err());
    }

    #[test]
    fn public_ceiling_withholds_emails_and_amounts() {
        let raw = crate::extract::Extracted {
            emails: vec!["a@b.com".into()],
            uuids: vec!["8d6e1f0a-4a57-4c3b-9f0e-2b1c3d4e5f60".into()],
            dates: vec!["2026-03-01".into()],
            amounts: vec!["€10".into()],
            note: None,
        };
        let out = apply_ceiling(raw, Level::Public);
        assert!(out.emails.is_empty());
        assert!(out.amounts.is_empty());
        assert_eq!(out.dates, vec!["2026-03-01"]);
        assert_eq!(out.uuids.len(), 1);
        assert!(out.note.as_deref().unwrap_or("").contains("withheld"));
    }
}
