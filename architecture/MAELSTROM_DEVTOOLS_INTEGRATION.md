# Maelstrom and Devtools operating boundaries

Status: owner-approved architecture direction, 2026-12-03. Implementation and
wire-schema adoption require their own claims, verification and independent
review. This document does not certify an integrated release or activate dispatch.
The [foundation boundary](../FOUNDATION_BOUNDARY.md) and
[operating model](../governance/OPERATING_MODEL.md) remain binding.

## Product and responsibility decision

Maelstrom is the shared native workbench. Devtools is its independently usable
operational service and CLI. Keep independently released repositories and explicit
process interfaces; a common user experience does not require one application
binary, Rust workspace, UI toolkit version or authority ledger.

| Participant | Responsibility and boundary |
| --- | --- |
| Maelstrom | Workspace and conversation presentation, pane lifecycle, desktop observations and execution receipts. Its executor enforces its own desktop resource ownership and action preconditions. Opening a pane grants no input or execution permission. |
| Devtools / Guild | Work decomposition, scheduling, provider selection, verification coordination, budgets, retained evidence and reviewed update decisions. Remains usable without Maelstrom, Zed or gitr. |
| Resource owner | Final admission and enforcement for repository writes, provider capacity, desktop input or verification execution. This is an authority role within the responsible system, not a new global service. |
| Aaroneous | Independently usable, qualified primitives. Neither Devtools nor Maelstrom becomes an Aaroneous build, test, release or runtime dependency. |
| Zed and gitr | Replaceable editor and Git clients behind explicit process adapters. Initial handoffs open a cited source location or the selected checkout. Credentials and Git mutation stay with their existing authorized owners. |
| Overwolf | Reference for controller, desktop workspace, compact view and secondary-display lifecycles. Adopt useful patterns in Rust; no platform dependency, overlay compatibility or game-event support is implied. |

Devtools owns orchestration of verification, not the truth of an executor's result.
Independent reviewers retain acceptance authority. Devtools coordinates updates
through trusted release policy; a candidate build cannot authorize its own
replacement or promote an arbitrary maintenance card into a release.

## Scheduling and execution authority

The scheduler proposes work; the resource owner admits a specific attempt and
enforces its effect scope. Budget reservation is necessary where spending applies,
but does not itself confer repository, provider or desktop authority. Multiple
schedulers may cooperate only when they do not become competing writers for the
same resource. Maintain one authoritative attempt identity per effect.

Before an effect, bind workspace, subject revision, current policy, resource,
principal, evidence and budget to the admitted attempt. The resource owner checks
that binding again at execution. Superseding rejection, revocation or source drift
must prevent an earlier recommendation from becoming an execution grant.

Lost acknowledgement means outcome unknown until retained evidence is reconciled.
Restart, elapsed lease time, pane closure and VM restoration do not prove an
external effect stopped or was undone. Preserve charges and evidence for uncertain
attempts; require explicit stopped-writer recovery until fencing is qualified.
Duplicate requests must not produce a second executable handle for a live attempt.

For Guild HTTP integration, obtain admission server-side after worker
authentication and trusted-base/suite/platform checks. Opted-in jobs must use the
admission boundary for both new claims and resume handling. Do not accept worker-
supplied authorization, budgets or preview reports as grants. Status and recovery
responses must not silently reissue execution authority.

## Shared contract requirements

These are semantic requirements for subsequent versioned contracts, not a new
published v1 schema. Adapt existing reports before replacing them. Define bounded
sizes, version negotiation, missing/unknown-field behavior, golden fixtures and
reader compatibility before adopting a wire format.

| Contract area | Required separation and binding |
| --- | --- |
| Workspace and source references | Stable registered checkout/worktree identity, exact revision, relative path, and observed content digest for dirty input. Display names cannot select resources. |
| Source work item | Original owner, original wording, source ID/revision and acceptance criteria. Preserve these facts independently of scheduler projections. |
| Scheduler proposal | Proposed observer, role, rationale, dependencies and blockers. A proposed observer is not the source owner or an accepted claimant. |
| Authority and attempt | Accepted claim reference, admitting authority, principal, exact scope, operation/attempt identity and resource binding. Imported source text does not grant authority. |
| Evidence and review | Content digest, provenance, verification method, environment, outcome and retained references. Distinguish unsigned observation, authenticated receipt and independent acceptance in types and presentation. Preserve interrupted/unknown outcomes and superseding decisions. |
| Intent and preferences | Owner goal and constraints, bounded acyclic decomposition, and inspectable/editable/deletable explicit preferences. Keep inferred preferences separate and scoped to a workspace. Suggestions cite criteria and evidence. |
| Pane and tool adapters | Compatible context version, allowed reads, visibility/focus behavior, offline fallback and explicit commands. Layout state is separate from operational state. |

Keep reports and conversations in bounded application messages or content-addressed
artifacts. Small telemetry transports carry bounded references where appropriate;
do not force full reports into telemetry payloads. A digest or correlation ID
provides binding, not authorization.

## Read-only workbench qualification

First reconcile the existing workspace-routing pilot, then deliver one Rust report
provider and one Maelstrom Operations pane that opens without attaching to a game.
Use built-in panes and explicit external-tool adapters before considering a dynamic
Rust ABI plugin host or an editor fork. If the studio cannot run independently of
game state, use a separate Rust presentation binary over the same service contract.

The first demonstration follows AutoWizard101's `CORE-KNOWLEDGE` source item:

1. With networking disconnected, select an explicitly mapped checkout and display
   the original owner, acceptance criteria, evidence and proposed observer separately.
2. Follow a workspace-validated citation into Zed and open the same checkout in
   gitr. Use a fixed configured executable and separate arguments; handle spaces,
   missing files and unavailable clients. A launch acknowledgement is not proof
   of displayed content. Mark citations drifted when their source no longer matches.
3. Switch to Aaroneous while a response is delayed. Check workspace/worktree identity,
   subject, input digest and request generation before accepting the response.
   Exercise two worktrees of the same repository and two clones with the same name.
4. Restart the UI and hide/close panes. Layout restoration and observation replay
   must not create claims, repeat effects or change ownership. Unmapped workspaces
   and missing offline evidence produce explicit unavailable or held states.
5. Display an unimplemented capability request as requested, never installed or
   callable. A local backend is available only when registered and actually usable;
   disconnected cloud adapters cannot be presented as available.

The UI may progress independently of controlled execution. A passing read-only
demonstration does not satisfy the effect-admission gate.

## Delivery and replacement gates

| Stage | Exit evidence |
| --- | --- |
| Baseline and read-only workbench | Reconcile pinned sources and existing lanes; retain explicit roots, revisions, dirty-input digests, per-host recipes and offline requirements. Pass the demonstration above. |
| Conversation and decomposition | Bounded goal DAG with cycle rejection; deterministic suggestions first; edit/dismiss/delete and stale-source refusal tests. Qualify inference adapters by measured benefit. |
| Simulation and evidence replay | Frozen fixtures produce stable interpretations across consumers. Fixture, simulation, VM, native-host and live-observation results remain distinguishable. Replay creates no work. |
| First controlled effect | One reversible maintenance action on a disposable checkout, admitted by its resource owner. Force duplicate request, lost acknowledgement, stale worker, revocation and missing signer. Retain exactly one effect or an explicit refusal/unknown outcome. |
| Shared primitive graduation | Two independent consumers demonstrate compatible use and shared fixtures before proposing a small Aaroneous primitive. Test one consumer rolling back while the other stays upgraded; Aaroneous builds independently. |
| Signed release and recovery | Pin component revisions, lockfile/artifact digests, licenses/notices, toolchains, protocol ranges and responsible maintainers. Exercise clean offline installation, interrupted update, compatible rollback and preserved claim/receipt history. |

Keep the release matrix in the existing release authority, not in another live
ledger. Compare adapter upgrades on identical retained inputs, including owner,
scope, freshness, refusals and unknown outcomes. Exercise editor replacement, Git
client UI-version changes and model-backend replacement without changing claims,
budgets or reviewer authority. Activate one writer at a time; retaining an old
executable alone does not establish a safe state rollback.

## Reconciliation and evidence provenance

The [master playbook](../governance/MASTER_PLAYBOOK.md),
[Guild initialization plan](GUILD_INITIALIZATION_PLAN.md) and
[coordination queue](../governance/COORDINATION_QUEUE.md) retain navigation,
qualification and live ownership. This architecture owns the cross-product
responsibilities; it creates no duplicate queue or ontology.

As inspected on 2026-12-03:

- C196 / [PR302](https://github.com/Aarogaming/aaroneous-devtools/pull/302)
  owns the read-only workspace-routing adapter and its report contract. Reconcile
  its current reviewed revision before integrating; do not recreate that provider.
- C197 / [PR303](https://github.com/Aarogaming/aaroneous-devtools/pull/303)
  supplies the separate read-only Maelstrom qualification adapter. Its observations
  do not authorize desktop execution or establish the complete workbench.
- C195 / [PR291](https://github.com/Aarogaming/aaroneous-devtools/pull/291)
  owns the proposed constellation ontology. Map shared references into accepted
  vocabulary or propose a reviewed extension; this document does not adopt it.
- Broker/admission [PR263](https://github.com/Aarogaming/aaroneous-devtools/pull/263),
  [PR264](https://github.com/Aarogaming/aaroneous-devtools/pull/264) and
  [PR265](https://github.com/Aarogaming/aaroneous-devtools/pull/265) remain separate
  integration work. Their existence is not HTTP dispatch or distributed durability
  qualification. Refresh actual heads, reviews and test evidence before adoption.

Owner-supplied source material: `Superstack/ROADMAP.md` and `Superstack/sources.json`
from the 2026-10-27 Codex visualization directory for chat
`01a17af7-3b33-7000-aa30-094e92a50260`. SHA256 respectively:
`4d2ae97e49820331274bcce5f9a67d2a1840ee9c0da8229104683a5b54213867`
and `cb747a872b6c7756b884aec13294b46933d25b2be3aa21d9f6347488b30e6ae4`.
The supplied inventory reports 31 Git files and five Zed snapshots. This adoption
checked its seven Devtools Git blob references at `831076015fae957a13e81e1fb90a023e48e24f85`
and inspected workspace pilot `f8a1d6d0`; it did not rerun all external-source,
license, client-build or integrated-system qualifications. The requirements above
are retained here so contributors do not need access to that local source folder.
