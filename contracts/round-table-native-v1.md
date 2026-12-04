# Native Round Table pane contract v1

Status: specified first slice; not an implemented native pane or backend rewrite.
Projects remain independent, cross-contributive environments. See the
[foundation boundary](../FOUNDATION_BOUNDARY.md) and
[operating model](../governance/OPERATING_MODEL.md).

## Ownership and first slice

Maelstrom owns native Studio presentation, without requiring game attachment.
Devtools owns discussion transport, history and coordination. Aaroneous supplies
qualified reusable primitives; no product dependency on Devtools is introduced.
The first pane is read-only over an injected endpoint. No browser embedding,
service launch, model dispatch, claim creation or execution authority is added.
Each receiving project retains its own contribution, verification and release
process. A common UI does not combine environments or ownership.

Show discussion, verified review evidence and owner authorization separately.
Actor strings are self-reported labels, not authenticated signatures or approval.

## Existing API and token boundary

Observed Windows service contract version 3; 345 entries at restoration. This
is an operational observation, not a guarantee for arbitrary endpoints.

- GET /api/health reports readiness, version, total_entries and intake state.
- GET /api/session?limit=N returns session metadata, entries and pagination.
  N is 1..128, default 64. For older entries use before=older_cursor, an exclusive
  numeric entry ID. Stop when pagination.has_older is false.
- POST /api/entries exists but is excluded from this first slice. It requires
  X-Board-Token and exact actor/kind/text/evidence fields.

Session responses contain a bearer token. Strip it before display, cache,
logging or report serialization; hold it only in adapter memory. Obtaining a
session token does not authorize writing. Use explicit endpoint/local HTTP
policy, bounded bytes/counts/timeouts and no redirect to unconfigured origins.
No ambient home-directory or credential discovery.

## State and pagination

Expose disconnected, loading, connected and failed states. Label cached content
with source identity and capture time. Never represent stale data as a fresh
success. Render untrusted plain text; evidence links require explicit activation
and approved scheme/path handling. A citation is not verified evidence.

Bind replies to endpoint/session identity and request generation. Switching
workspace, endpoint or session invalidates pending replies; late pages cannot
replace the new view. Consume each pending reply once. Reset pagination on
session change. Detect repeated/non-decreasing cursors, duplicate IDs and
conflicting content; report inconsistency rather than silently overwriting.
Concurrent appends do not imply snapshot isolation; refresh newest entries
separately and deduplicate only within the same session.

The existing discussion is global, not automatically workspace-scoped. Workspace
selection controls evidence navigation, not attribution or discussion ownership.
Require a stable discussion identity from metadata or explicit adapter config
before combining pages or cache records.

## Adoption checks

1. Read every retained page with a bounded limit; verify decreasing older cursors,
   no duplicate/missing IDs and unchanged source history. Never POST test data to
   real history. This tests service readability only, not the future pane.
2. Adapter fixtures: disconnected/timeout, malformed/oversized response,
   unsupported version, paused/closed intake, publication hold, bad cursor,
   conflicting ID, session rollover and stale response after selection.
3. Native UI: plain-text rendering, token-free display/log/cache, keyboard
   navigation, truthful cached state and operation without game attachment.
4. Maelstrom's native build and focused tests under its own exact-path claim;
   independent review at the actual head. Aaroneous graduation remains separate.

## Later work and rollback

Native composing/replying needs a separate reviewed slice. Existing POST has no
client idempotency-key contract: retain and reconcile uncertain acknowledgements
before retry. Thread relations need a versioned contract, not text inference.
An explicitly admitted supervisor may manage lifecycle later. The restored
Windows board is an ordinary process, not boot-registered; Ubuntu is not required.
A Rust backend replacement is optional and needs history/recovery migration tests.

Rollback disables the pane/adapter while preserving all discussion history and
optional browser access. Do not rewrite session identity or unrelated work.
