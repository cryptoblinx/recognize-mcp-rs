# recognize-mcp-rs

![recognize-mcp-rs cover](assets/cover.jpg)

Read-only MCP server with one tool: `extract_fields`. It pulls **emails**, **UUIDs**, **dates** and **money-like amounts** out of messy text with regexes — no LLM and no network. Agents use it so they do not burn context re-parsing the same string.

## Caps

| Limit | Value |
| --- | --- |
| Input | 8_000 characters |
| Output JSON | 8_000 characters |
| Hits per category | 20 |

## Sensitivity ceiling

Honors Agent Raft [`RAFT_SENSITIVITY_CEILING`](https://github.com/cryptoblinx/agent-raft/blob/master/SECURITY.md):

| Ceiling | Returned |
| --- | --- |
| `public` | dates, UUIDs only (emails + amounts withheld) |
| `internal` (default) | all categories |
| `restricted` | all categories for this tool; still no network |

Withheld fields leave a short `note`. Audit logs tool name, allow, ceiling, and counts — not raw text.

## Configure (Cursor)

```json
{
  "mcpServers": {
    "recognize": {
      "command": "recognize-mcp-rs",
      "env": {
        "RAFT_SENSITIVITY_CEILING": "internal"
      }
    }
  }
}
```

No API keys. Office first; open-source when sanitized (this crate has no secrets).

## Tests

```
cargo test
cargo clippy --all-targets -- -D warnings
```
