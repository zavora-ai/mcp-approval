# Changelog

## [1.0.0] - 2026-06-09

### Added
- 17 MCP tools: 3 workflow-template + 6 request/lifecycle + 6 decision/collaboration + 2 agentic
- Multi-stage approval **workflow engine** with configurable stage rules: `all_of`, `any_of`, `quorum`
- Decisions: approve / reject / request_changes / abstain, with automatic stage evaluation and advancement
- **Delegation** (votes recorded on behalf of the delegator) and **escalation** (reassign active stage)
- Eight default workflow templates spanning the legal and media-content agents:
  Board Consent (quorum), Contract Review (Legal→Finance→Exec), Policy Review, Brand Compliance,
  Content Localization, Publishing QA, Rights Clearance, and Social Post
- `intake_and_route` — create + submit + auto-select default workflow in one step
- `request_status` — concise workflow position with approvals-vs-needed and outstanding approvers
- `my_queue` — per-approver pending queue
- Immutable per-request audit trail (actor, action, timestamp) for defensible legal/board records
- SLA/expiry clocks on stages and requests; comments and URI-referenced attachments
- Gated governance writes (`decide`, `cancel_request`, `escalate`, `delegate`)
- `adk-mcp-sdk` HealthCheck + validated `mcp-server.toml` manifest
- 14 tests (11 engine + 3 manifest); verified end-to-end over MCP stdio (quorum + sequential + delegation)
