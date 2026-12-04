# Foundation Boundary

`aaroneous-devtools` is the private foundation and operations workspace for Aaroneous-adjacent
work. It contains reusable developer setup, operational automation, evaluation harnesses, and
private experiments that support Aaroneous without becoming part of its product contract.

It is not a generic archive for retired framework source. Aaroneous Git history is authoritative
for removed product artifacts. A transferred item must have a maintained foundation or operations
use case, a named responsible seat, documented inputs and outputs, and no dependency path back into the
Aaroneous workspace, CI, release, or runtime.

## Dependency direction and proving ground

Devtools is Aaroneous's gatekeeper, scratchpad and operator/adapter layer. Its target
server runs on explicitly selected stable Aaroneous capabilities; Aaroneous never
depends on devtools. Guild/steward and brainstorm policy remain devtools concerns
while they are stabilized and tuned. Only narrowly contracted, independently
verified capabilities graduate into Aaroneous through separate product changes.
No new dependency, installation or graduation is established by this direction.
See [constellation operations](architecture/CONSTELLATION_OPERATIONS.md) for the
target boundary, staged adoption and current limitations.

## Owner-adopted combined-stack direction - 2026-12-03

The combined program composes independently maintained projects around these
roles. This is an adopted architectural direction; implementation, integration,
release and execution remain subject to their existing verification and authority.

| Layer or participant | Responsibility |
| --- | --- |
| Aaroneous: machine-facing foundation | Closest to the machine: reusable Rust primitives, explicit hardware/OS and capability boundaries, fixed-memory contracts and deterministic execution where the component profile requires them. Aaroneous remains useful and buildable independently. |
| Maelstrom: executive workbench and execution | Closest to the executive branch: presents intent, work, conversations and evidence in the native workbench, and performs specifically admitted desktop/domain actions through its own executor. Its resource owner enforces preconditions and execution authority. Executive responsibility does not grant unrestricted machine access. |
| Devtools: contribution and alignment system | Works behind the scenes across projects: contribution intake, coordination, scheduling proposals, independent verification/review, patch preparation, trusted updates and compatibility/alignment. It coordinates the responsible repositories and executors instead of replacing their authority. |
| Zed, gitr and other selected projects | Supply replaceable editing, Git and other capabilities through explicit, versioned adapters. A combined user experience does not require shared Rust UI objects, credentials, repository history or one release cadence. |
| Overwolf patterns | Inform controller, workbench, compact-view and secondary-display lifecycles implemented in Rust. Pattern reuse does not establish an Overwolf dependency, supported overlay or game-event integration. |

Each project remains its own development and execution environment. They are
cross-contributive: Devtools prepares and verifies contributions to Aaroneous
and Maelstrom; Maelstrom exposes consumer needs and contributes reusable
improvements; Aaroneous supplies qualified components to both. The owner's
scripts-library analogy describes discoverable, reusable capabilities under
Aaroneous's existing Rust component profiles. Contributions cross boundaries as
scoped, reviewable changes; the receiving project retains dependency admission,
verification and release. This does not create a monolithic runtime.

The native [Round Table pane contract](contracts/round-table-native-v1.md) makes
this cooperation accessible in Studio through a replaceable service adapter.
The pane is specified, not yet implemented or installed.

Aaroneous owns low-level reusable capability contracts; Maelstrom owns executive
presentation and its desktop/domain execution; Devtools owns the development and
maintenance coordination between projects. Scheduling a job, reviewing it and
admitting an effect are distinct decisions. A proposed observer is not the source
owner or an accepted claimant. The owner of the repository, provider capacity,
desktop or verification environment must admit and enforce each effect attempt.

The first integration is a read-only Maelstrom Operations pane over an explicitly
selected workspace report, with source/evidence navigation and user-invoked Zed
and gitr handoffs. Opening the workbench must not require game attachment. Delayed
responses must remain bound to checkout/worktree identity, subject revision,
input digest and request generation when the user switches workspaces. Preserve
offline held/unavailable states and distinguish requested capabilities from
installed, verified ones.

Graduate a small primitive into Aaroneous only after two independent consumers
demonstrate compatible use, shared fixtures and a reversible migration under
Aaroneous's own contracts and native gates. Keep full reports and conversations
outside the small telemetry transport. No product build, CI, release or runtime
dependency on Devtools is introduced. A pane, report, correlation ID or content
digest confers no execution authority.

The existing [constellation operations](architecture/CONSTELLATION_OPERATIONS.md)
retains architecture navigation; the [operating model](governance/OPERATING_MODEL.md)
and [coordination queue](governance/COORDINATION_QUEUE.md) retain standards and
live ownership. This direction does not create a second scheduler, claim ledger,
product runtime or automatic writer. Unknown outcomes require retained evidence
and reconciliation before retry; restart or elapsed lease time alone does not
prove that an earlier effect stopped.

## Companion flexibility

Devtools follows the [companion operating model](governance/OPERATING_MODEL.md), not Aaroneous's zero-allocation execution-plane constraints. Ordinary Rust services, heap allocation, async I/O and a TypeScript presentation client are acceptable here. Maintained policy remains Rust-first; quick research and thin platform adapters stay isolated.

User-approved patches may flow from devtools into an isolated Aaroneous branch and pass Aaroneous's native gates. This is a development action, not a dependency from the framework back into devtools. No autonomous writer may overwrite shared product work or treat generated output as verified.
