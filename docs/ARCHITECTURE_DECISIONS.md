# XiToc architecture decisions

Audit baseline: main `8fc0f94`, 2026-11-02. These records describe decisions visible
in code and repository contracts. They are not reconstructed meeting minutes.
“Documented” means the rationale is present in repository guidance or design docs;
“inference” identifies a consequence supported by the implementation. Where the
original selection rationale is unavailable, it is explicitly unknown.

See [CODEBASE_GUIDE.md](CODEBASE_GUIDE.md) for implementation flow and
[DEVELOPMENT_LOG.md](DEVELOPMENT_LOG.md) for commits/PRs. Source links below are
relative to the repository, not an external library API reference.

## ADR-001 — Rust with pinned egui/eframe and one binary crate

**Decision/status:** Implemented. One edition-2024 binary crate with egui and
eframe pinned to 0.37.0; Rust minimum 1.95. Native and WASM entry points share
modules. The app uses `App::ui` and Glow. No `lib.rs`, workspace crates or separate
web frontend exist. Evidence: [Cargo.toml](../Cargo.toml), [main.rs](../src/main.rs),
[app.rs](../src/app.rs), [AGENTS.md](../AGENTS.md).

**Rationale:** Rust, egui/eframe and native/web parity are explicit product
constraints. ARCHITECTURE's “Start simple” guidance supports a single crate before
splitting. The original comparative rationale for egui versus other toolkits,
Glow versus alternatives, and the exact release selection is unknown.

**Benefits:** One editor implementation and pinned UI API; Cargo.lock supports
reproducible dependency resolution. **Tradeoffs:** Platform capability gaps and
immediate-mode UI/input details remain application concerns; module boundaries
are conventions rather than enforced crate dependency barriers.

**Future consequences:** Keep shared modules target-compatible. A crate split
should follow actual isolation needs, not assume the old proposed directory tree
already exists. UI upgrades must consciously verify native and WASM APIs together.

## ADR-002 — Shared editor with explicit platform adapters

**Decision/status:** Implemented. `main` selects `run_native` or `WebRunner` via
cfg; storage selects capability-relative native IO or browser dialog import/export.
The same `XiTocApp`, `Editor`, `Canvas`, geometry and journal run on both targets.
Evidence: [main.rs](../src/main.rs), [storage/mod.rs](../src/storage/mod.rs),
[storage/web.rs](../src/storage/web.rs), [web_pressure.rs](../src/web_pressure.rs).

**Rationale:** Documented platform policy requires one Rust editor, local-first
operation and no backend. Websites cannot silently inspect a user's disk.

**Benefits:** Geometry and behavior fixes share tests across layouts/platforms.
**Tradeoffs:** Web import/export is not filesystem parity; native dialogs/scanning
and web completion events have different lifecycles. Some adapter code uses egui
context for repaint, so not every non-widget module is platform-neutral.

**Future consequences:** Browser directory handles need permission/capability
semantics and fallback; they cannot be documented as an existing feature. Future
platform work must preserve shared semantic types and truthful completion status.

## ADR-003 — Immutable document kind, identity separate from location

**Decision/status:** Implemented. `DocumentData` owns a UUID and tagged `Layout`;
`kind()` derives Page/Whiteboard. `Document` adds `Location` and read-only state.
Blank creation fixes the kind. Evidence: [document.rs](../src/document.rs),
[app.rs](../src/app.rs), [PRODUCT.md](PRODUCT.md).

**Rationale:** Documented requirement: type is chosen at creation, not an editor
mode, and moving a real PDF must not change its semantic identity.

**Benefits:** No competing type/layout state; refresh can recognize moved native
notes by UUID. **Tradeoffs:** Schema 1 is limited to one A4 page; ordinary external
PDFs get temporary classification UUIDs, not stable native identities. Tabs are
initially deduplicated by location; refresh handles only unique UUID matches.

**Future consequences:** Adding pages requires a deliberate schema/ownership
contract. Stable PageIds must replace index-based ownership before page reordering.
Ambiguous duplicate native UUIDs need explicit handling rather than guessed paths.

## ADR-004 — Real native folders, virtual Explorer categories

**Decision/status:** Implemented. Explorer projects a single `Folder` tree into
Pages/Whiteboards; it does not create category directories or duplicate files.
`Workspace` uses a selected-root `cap_std::fs::Dir`, bounded synchronous scans,
relative-path validation and symlink rejection. Evidence:
[storage/native.rs](../src/storage/native.rs), [ui/explorer.rs](../src/ui/explorer.rs).

**Rationale:** AGENTS/PRODUCT require real user files and no scanning outside the
selected workspace. Capability-relative IO supports that boundary even during
path replacement races; storage tests exercise failure/escape paths.

**Benefits:** Familiar files/folders and bounded traversal. **Tradeoffs:** Up to
4096 entries are scanned and PDFs decoded synchronously; large or slow workspaces
can pause the UI. UTF-8 filenames and hard-link publication restrict compatibility.

**Future consequences:** An asynchronous scanner would need result generations,
cancellation and dirty-tab reconciliation. Rename/move/delete UI must preserve
workspace-relative identity and the existing discard/read-only policies.

## ADR-005 — Single PDF with two synchronized representations

**Decision/status:** Product contract with a partial implementation. Blank schema-1
PDF creation/decoding is implemented; editable ink persistence is not. Eventual
output must contain conventional visible graphics and matching embedded edit data
named `XiToc/document.json`, with all required resources in the same file.
Evidence: [pdf.rs](../src/pdf.rs), [PDF_FORMAT.md](PDF_FORMAT.md), AGENTS.

**Rationale:** Explicit requirement: a native note must be independently viewable
as one PDF and re-editable without proprietary adjacent sidecars.

**Benefits:** One portable canonical file; ordinary viewers can display future
visible output without understanding private edit data. **Tradeoffs:** Every
supported object needs both visible PDF output and semantic decoding, with
version/resource validation and safe updates. External editors may remove or
invalidate the private attachment.

**Future consequences:** M2 must introduce a complete versioned snapshot, blank
schema migration, saved-revision tracking, matching normal-viewer/semantic round
trips and failure-safe update writes. Current serde-ready strokes/clipboard do
not satisfy this gate. Do not add ink fields to the blank codec without both
representations and tests. No PDF/A conformance is claimed.

## ADR-006 — Preserve unknown PDFs and unsaved ink rather than imply a save

**Decision/status:** Implemented safeguards. External PDF content has no preview
renderer and is read-only. Unknown/malformed edit payloads error. Dirty tabs block
stale-original-byte export; Ctrl/Cmd+S reports missing M2 persistence. Close,
workspace replacement and native quit ask before discarding; browser beforeunload
uses the app's dirty flag. New native blank files use synced no-clobber publication.
Evidence: [app.rs](../src/app.rs), [pdf.rs](../src/pdf.rs),
[storage/native.rs](../src/storage/native.rs), [index.html](../index.html).

**Rationale:** Explicit data-preservation requirements and a deliberately staged
blank-only codec. Browser dialog completion cannot establish a durable disk save.

**Benefits:** Avoids rewriting unfamiliar graphics or presenting blank original
bytes as current ink. **Tradeoffs:** Current handwriting can be lost on forced
exit; prompts are not recovery. No general existing-file atomic update exists.

**Future consequences:** Recovery, autosave and saved revision need a real content
lifecycle. Creation failure after hard-link publication (for example later
unlink/directory-sync failure) can leave the new destination present despite an
error result; update/create recovery semantics should distinguish publication
from acknowledgement. This is a code-ordering observation, not a reproduced bug.

## ADR-007 — Editable local vector geometry with separate placement and view

**Decision/status:** Implemented. `Stroke` keeps raw f64 points, optional pressure,
captured style and smoothing tag. `Placement` maps immutable local content through
anchored uniform scale/translation/rotation; `Transform` independently maps world
to view. Partial survivors are explicit `PolylineV1` vectors in local space.
Evidence: [drawing.rs](../src/drawing.rs), [object.rs](../src/object.rs),
[partial_erase.rs](../src/partial_erase.rs).

**Rationale:** Documented need for editable ink, DPI/zoom independence, precision
far from origin and whole/partial erasing without flattening. Reanchoring and local
f64 arithmetic support precision; screen conversion occurs at rendering boundaries.

**Benefits:** Transforms preserve input/style; future PDF output can use vector
semantics. **Tradeoffs:** Derived paths and meshes must agree with erasing/hits;
raw and derived geometry consume memory. Uniform scale avoids a more complex
stroke-width rule, but nonuniform stretch is unavailable.

**Future consequences:** Rotation now has a group handle/menu; Arrange remains
an internal API. New object
geometry must define local bounds, inverse transforms, width/resize semantics and
page ownership. Page clipping and pressure envelopes must agree across rendering,
selection, erasing and future PDF graphics.

## ADR-008 — Local incremental smoothing and shared pressure geometry

**Decision/status:** Implemented. Adaptive smoothing uses spatial local filtering
and quadratic joins, fades near sharp turns, preserves endpoints and only updates
a bounded trailing region. Pressure interpolation follows position weights.
Monoline/Highlighter ignore force thickness; Pressure Pen captures response.
Evidence: [smoothing.rs](../src/smoothing.rs), [pen.rs](../src/pen.rs),
[PRESSURE_INPUT.md](PRESSURE_INPUT.md), ARCHITECTURE's smoothing section.

**Rationale:** Documented comparison favored local position-only processing over
inventing timestamps for a temporal filter. Versioned tags preserve old appearance;
synthetic pressure tests are explicitly separate from hardware verification.

**Benefits:** Predictable bounded incremental work, stable release geometry,
consistent pressure rendering and clipping. **Tradeoffs:** It is an application
algorithm, not unrestricted brush simulation; force delivery depends on backend,
OS and device. Linux/macOS native currently use constant-width fallback.

**Future consequences:** New algorithms need explicit tags, deterministic geometry
and legacy handling. Hardware certification and native tablet adapters remain
separate work; compile success cannot establish pressure quality or latency.

## ADR-009 — Cached geometry and spatial broad phases

**Decision/status:** Implemented. `Canvas::Cached` holds paths/pressures and
view/DPI-keyed Arc mesh chunks. `Preview` invalidates trailing chunks; the object
hierarchy keys off committed drawing revision, and partial paths use blocks of
16 segments. Evidence: [canvas.rs](../src/canvas.rs),
[eraser_index.rs](../src/eraser_index.rs), [partial_erase.rs](../src/partial_erase.rs).

**Rationale:** Documented eraser-lag issue #14 and smoothing performance goals;
benchmarks compare indexed work against the original scan.

**Benefits:** Idle frames reuse meshes and distant eraser samples avoid full-path
scans. **Tradeoffs:** First-query index setup and changed-object geometry still cost
work; genuinely dense overlap cannot be pruned away. Cache invalidation must follow
placement/view/revision changes. Large documents/history remain memory-intensive.

**Future consequences:** New object types must extend indexing/render dispatch
without rebuilding every object on each sample. Benchmarks are CPU regressions,
not cross-device display-latency guarantees; tune only with recorded workloads.

## ADR-010 — Per-editor reversible delta journal

**Decision/status:** Implemented. `Drawing` has `Command::{Insert, Erase, Replace}`,
cursor and revision. Commands retain affected Arc strokes/indices, with one command
per gesture/batch; new edits truncate redo. Selection is transient, not its own
canonical undo stream. Evidence: [drawing.rs](../src/drawing.rs),
[canvas.rs](../src/canvas.rs), [canvas_selection.rs](../src/canvas_selection.rs).

**Rationale:** ARCHITECTURE explicitly calls for command-based history rather than
whole-document clones per pointer event. Tests require exact IDs/order/style on
undo/redo and isolated document histories.

**Benefits:** Exact reversible edits with shared unaffected objects and efficient
bulk erase/restore. **Tradeoffs:** No history size limit, persistence or crash
recovery; transformed targets clone affected stroke payloads on commit. A future
saved baseline cannot be modeled by the present “any ink means dirty” predicate.

**Future consequences:** New semantic object commands must restore relations,
ownership and order atomically. Add saved revision/recovery policy before M2
save/autosave; define memory policy if long sessions become a problem.

## ADR-011 — Small object protocol before implementing future content types

**Decision/status:** Implemented foundation. `CanvasObject`, `ObjectType` and tagged
`ObjectSnapshot` describe the common interface; only Stroke exists. The canonical
store/journal remain stroke-specific. ID lookup/ordered traversal, uniform
transforms, rotation, z-order and normalized anchors are exposed internally.
Evidence: [object.rs](../src/object.rs), [drawing.rs](../src/drawing.rs),
[CREATIVE_TOOLS.md](CREATIVE_TOOLS.md), PRs #28/#29.

**Rationale:** Documented scope favors a simple extensible architecture and avoids
placeholder future tools or a large rewrite. Connector identity/geometry must be
available before connectors themselves.

**Benefits:** Existing ink/caches remain intact; future attachments can resolve
IDs and local anchors after transforms. **Tradeoffs:** This is not yet a fully
heterogeneous store. `object(id)` is linear; rendering/selection still dispatch
through strokes. Normalized anchors do not implement routing or relation updates.

**Future consequences:** When a second type ships, extend the same store/journal
and rendering/hit dispatch. Do not create a separate per-type order/history.
Connector copy/delete needs remapping/detach policy; page-index migration and
versioned PDF resource contracts remain prerequisites for their related features.

## ADR-012 — Transient scoped selection and bounded clipboard interchange

**Decision/status:** Implemented. Selection IDs/derived bounds and gestures stay in
the editor. Picking chooses topmost envelope; lasso requires full strict envelope
containment. Move/resize previews reuse caches and commit on release.
The Selection/Lasso follow-up makes canvas Escape cancel a live gesture and clear
membership together, as explicitly requested; focus-loss cancellation retains
membership. This changes transient interaction only, without adding history. Clipboard
version 1 shares snapshots with limits and a session fallback. Evidence:
[selection.rs](../src/selection.rs), [canvas_selection.rs](../src/canvas_selection.rs),
[object_clipboard.rs](../src/object_clipboard.rs), [UI_DESIGN.md](UI_DESIGN.md).

**Rationale:** M1.4 explicitly settles page-local scope, full-envelope lasso,
non-destructive transforms, bounded payloads and native/web clipboard restrictions.

**Benefits:** Canonical content excludes handles/hover; cancellation is cheap;
copy/paste has explicit fresh identities and no arbitrary-text object creation.
**Tradeoffs:** Conservative rounded highlighter envelopes differ from exact flat
nib pixels. Selection is page-local and scale is proportional; clipboard caps
limit large transfers. Session fallback is not an OS clipboard guarantee.

**Future consequences:** New content variants need meaningful hit/lasso policies,
copy/reference validation and focus/shortcut behavior. Never serialize derived
selection state as saved object content.

## ADR-013 — Local application preferences independent of notes

**Decision/status:** Implemented schema-5 preferences store theme, Explorer,
preset library, eraser defaults/mode and middle-button navigation. Framework
storage is keyed `XiToc/preferences`; schema 1–4 migrations are explicit. Note
contents/workspace handles are excluded; generic egui memory persistence is off.
Evidence: [settings.rs](../src/settings.rs), [pen.rs](../src/pen.rs), [app.rs](../src/app.rs).

**Rationale:** Documented application-settings milestone separates device defaults
from portable note data and preserves unreadable future preferences until a user
explicitly changes something. Original choice of eframe storage over alternatives
has no recorded comparative evaluation.

**Benefits:** Existing ink captures complete style rather than depending on preset
identity at reopen. **Tradeoffs:** Clearing browser site data removes preferences;
native Storage has no durable-write Result. Preset state, schema-1 document data,
and clipboard versioning are separate contracts.

**Future consequences:** Do not place future note data in application preferences.
M2 must store self-contained captured object styles/resources inside the PDF.

## Audit risks and documentation follow-ups

These are observations/prerequisites, not authorization to refactor:

- **Ink durability:** session ink has neither save nor recovery. Preserve current
  guards until both PDF representations and failure-safe writes exist.
- **Synchronous work:** workspace scan/load/PDF parsing runs on the UI action path;
  existing count/size limits bound inputs but do not guarantee responsiveness.
- **Growth:** command history, raw ink and caches lack aggregate memory budgets.
- **Evolution:** semantic modules are not isolated crates; object store/journal
  still know Stroke, and page ownership is index-based. Future types/pages must
  resolve these seams without parallel canonical state.
- **Trust boundary:** serde decoding alone does not validate a semantic object.
  Drawing/clipboard validate accepted mutations, but M2 needs its own complete
  bounded decoder/migration/resource validation before enabling saved ink.
- **Platform verification:** CI compiles/checks platforms; no committed automated
  real-browser or physical-stylus harness certifies input delivery/latency. Existing
  screenshots/manual records are milestone evidence, not current universal proof.

Future documentation should accompany real implementation decisions: M2 snapshot
schema/PDF graphics/resources and recovery protocol; stable PageId/multipage
migration; second-object store/journal dispatch; connector attachment deletion and
copy semantics; text/font/image resource limits; formula renderer evaluation;
browser directory capabilities; measured asynchronous IO and hardware support.
The original toolkit/renderer selection comparison remains unknown rather than
being backfilled with invented historical reasons.

## ADR-014 — Uniform handwriting resize and cached rotation previews

**Decision/status:** M1.4 manipulation implements a rotation handle with logical
center pivot, angle unwrapping and 15-degree Shift snapping. Existing movement,
uniform corner resize, duplication and journal commands remain shared. Cut stores
a validated bounded clipboard bundle before deletion; arrow nudges reuse page-
constrained translation. Evidence: `canvas_selection.rs`, `selection.rs`,
`canvas.rs`, `manipulation_tests.rs` and the M1.4 manipulation interaction contract.

**Rationale:** The requested manipulation task prioritizes editable raw ink,
pressure appearance, one command per drag and responsiveness. Proportional resize
preserves the circular pressure envelope; an anisotropic ink stretch would need
a deliberately different nib/render/hit/erase contract. Future box-like types can
opt into nonuniform resize via semantic geometry rather than silently distorting
handwriting. The original toolkit choice is not reconsidered by this decision.

**Benefits:** Raw samples/style/IDs remain unchanged; all edits use the same journal.
Move/resize keep their layer-transform fast path. Rotation reuses tessellated mesh
vertices, updates once per changed frame and shares idle preview Arcs.
**Tradeoffs:** egui's layer transform cannot rotate; changed rotation frames must
visit visible selected vertices and may copy renderer-held mesh Arcs. Page rotation
uses conservative centerline bounds and can stop before a more exact contour would.
Handwriting does not support independent X/Y stretch; a 1-point longest-extent
minimum prevents further collapse. System clipboard completion is not acknowledged
by egui, so Cut relies on the session copy as well as the standard clipboard request.

**Future consequences:** New object types must supply geometry, bounds, resize
policy, rendering/hits and relation-aware journal adapters in the existing store.
They must not create a second selection/history engine. Box/text resizing can
change intrinsic geometry under its own rules; any general affine ink transform
needs an explicit elliptical-envelope contract. Connector anchors already resolve
through placement but routing/remapping/deletion policies remain separate work.

**Browser integration evidence:** Firefox page Select All included the HTML canvas;
starting an object drag could initiate native browser DND and lose move/release
input. A canvas-only A/D key-default/dragstart guard in `index.html` prevents that
without suppressing clipboard events or eframe's separate text-agent shortcuts.
This addition follows a reproduced runtime failure, rather than a toolkit rewrite.

## 2026-11-04 — Unified Selection modes (#34)

Keep the existing Select/Lasso dispatch values as transient Rectangle/Lasso modes
behind one top-toolbar button. Both modes share picking, handles and transform
commands; the dropdown mode is recalled when returning from another drawing tool.
Rectangle geometry uses the same transformed path/pressure cache and object bounds
index as lasso/erasers. Its exact predicate covers the rounded tapered envelope,
using horizontal endpoint direction for containment versus crossing. Zero horizontal
displacement is containment; changing direction recomputes candidates immediately.

This avoids a second object store/history engine and preserves immutable raw ink.
Candidate IDs reuse vector capacity during pointer sampling; preview outlines use
cached bounds instead of allocating copies of every path each frame. Lasso keeps
its existing indexed strict containment. The first content adapter remains Stroke;
future object types need exact geometry dispatch in the same selection pipeline.
Modifiers are captured at pointer-down, Alt before Shift; handles take priority
except Alt bypasses them. Shift-click addition is idempotent. Region previews do
not change canonical content or add history entries. No persistence schema changes.


## 2026-11-04 — Positive-scale placement reflections (#33)

Extend Placement with two default-false axis reflection flags applied before
rotation. Compose flags with XOR, reversing previous rotation handedness when the
next transform has an odd reflection. Inversion reverses rotation before applying
the same axis signs. Horizontal and vertical world flips are exact sign changes,
so they need no negative widths, raw-point rewrites, π rotation approximation or
separate object/history engine. Existing batch transform validation/journal,
geometry caches and selection refresh remain authoritative.

Two flags retain direct axis semantics and avoid accumulated angle changes for
repeated flips. This representation includes redundant equivalent rotations, but
remains finite, invertible and compatible with existing positive uniform scale.
Legacy semantic snapshots omit/default flags; older decoders reject reflected
clipboard content explicitly. No persisted PDF payload changes are introduced.
Future text mirrors glyphs; groups transform descendants once; connector anchors
retain local coordinates/stable target IDs and resolve through Placement. Future
relation-aware journal/routing adapters must implement these policies explicitly.


## 2026-11-04 — First-class shapes in the common store/journal (#24 creation slice)

Extend ObjectSnapshot with Shape and use the tagged snapshots as Drawing's one
canonical ordered sequence. Variants retain immutable Arc content. Existing ink
code consumes a derived Arc-only stroke view, not an independent canonical store.
A derived live-ID set validates uniqueness efficiently; append command/view paths
remain incremental. This adapts ADR-011's second-type boundary without rewriting
smoothing/erasing or adding per-type histories/order lists.

Shape geometry stays typed: positive Box size/kind/radius or directed Segment
endpoints/optional head. Shared Placement handles movement, proportional group
resize, rotation/reflection. Single box/endpoint edits replace geometry in the same
journal, preserving identity/style/ownership. Future style fields are captured now,
with no formatting/text UI. Z-order is derived from the single ordered store.

Tradeoffs: preserving the specialized ink view uses an extra vector of Arc
references; non-append commits refresh that view and IDs. Shape contour/mesh
adapters are independent of stored geometry and have bounded curve tessellation.
Selection is sub-point contour geometry (0.025 pt), rather than analytic conic
intersection; rendering targets physical-pixel tolerance and caches idle meshes.
Group/ink resizing remains uniform; a singleton non-circle box can change local
axes independently without inventing anisotropic handwriting transforms.

#24's actual description also requires styling and embedded/shared text, beyond
this user-authorized basic-creation slice. Reference it without closing it. Future
styling can use ShapeStyle plus replace_shape; connector IDs/perimeter routing,
text/font resources, grouping and PDF persistence still need explicit adapters.
Current lines/arrows are freestanding. Existing reflection/text policy remains.


## 2026-11-05 — Drag ownership is independent of visibility

The first Shapes dragging follow-up retained a latent ink preview bug:
`Painter::with_clip_rect` intersects in the painter's current coordinate frame.
Passing the inverse-transformed viewport therefore double-clipped moving objects.
A regression proved that even a 50-point move reduced the global clip; larger
jumps emptied it. Use `set_clip_rect` to replace it with the correct layer-space
viewport. Both ink and shapes use this helper.

A second failing sequence proved `PointerGone` discarded a held group session.
eframe 0.37 sends it on canvas mouseleave while continuing document-wide mouse
move/up delivery. Keep session ownership until release or genuine cancellation;
forward explicit browser mouse pointercancel, without adding competing movement
handlers or mouse capture. Preserve existing pen pointer capture.

Transform sessions explicitly freeze membership, source snapshots, view/revision
and original geometry. Cached mesh previews remain transient; there is no
incremental geometry mutation, animation, auto-pan or PDF change. A view/content
change cancels instead of silently rebasing. This keeps existing Page limits and
undo semantics while allowing unrestricted Whiteboard viewport crossings.


## 2026-11-06 — Formatting uses object patches and the shared journal

Keep captured styles on Shape, radius in Box geometry and the existing end head
in Segment. Add an explicit border-enabled flag (rather than losing the preferred
width/color) and a start-head style flag; both have backwards semantic defaults.
Both heads derive from directed local endpoints before Placement, so no cached
screen-space head positions can become stale during transformations.

One typed StylePatch applies only supported properties. Batch formatting validates
all target snapshots before replacing any; unchanged objects preserve Arcs. Reuse
the existing Replace command, merging a continuous widget gesture only while its
revision and prior snapshots agree. This avoids extra undo entries without a
second formatting history or changing the movement preview/commit protocol.

Persist ShapeDefaults solely in existing application preferences, snapshotting on
creation press. Tradeoff: alpha retains the existing byte representation, so UI
percentages round to 1/255 increments; radius drawing clamps on later shrinking.
The actual matching issue is #24 with no comments and includes out-of-scope shared
text. Reference it without Fixes; magnetic connectors and PDF saving remain future.

## 2026-11-06 — Measure patterns before view transforms; retain joined paths

Solid borders must use cyclic tessellation; repeated endpoint coordinates on an
open path do not supply a cyclic join. egui's dashed helper keeps length phase
across edges but emits separate segment shapes, so it cannot provide a joined
dash across a corner or a balanced closed seam. Its dot helper likewise does not
fit a closed perimeter. Introduce one pure MeasuredPath and one cached rendering
adapter, with limited miter/bevel joins and independent semantic pattern lengths.
Closed fitting scales dash/gap uniformly (retaining their ratio) and puts the seam
in a gap. Dots remain uniformly distributed, reducing count globally to avoid
geometric overlap. Extremely dense output is bounded to 8192 marks. These fitting
policies must be replicated by future PDF export rather than silently reverting
to per-edge/different screen-space patterns.

The actual running WASM app reproduced a second root color popup closing the
parent formatting menu. Inline RGB/HSV selection avoids that competing popup
lifecycle, as the existing pen settings already do. Keep RGB edits and hex input
separate from captured alpha to avoid premultiplication or implicit opacity loss.
No connector relations or saved-PDF schema changes are part of this correction.


## 2026-11-07 — Connectors use stable ports and relationship-aware transactions

Represent straight connectors as distinct semantic snapshots with stable IDs,
Free or Attached endpoints, local cardinal port identities and last-position
fallbacks. Reuse ShapeStyle/arrowheads and existing cached stroke-pattern rendering.
Cardinal anchors are exact for the supported convex shapes and stay meaningful
through rotation/reflection; triangle side anchors are actual edge intersections,
not box-edge points. No screen-coordinate or nearest-point reattachment on move.

Keep an ObjectId lookup and reverse incident-edge index alongside existing derived
ink views. Preview resolution reads only referenced shape previews; committed node
changes replace incident fallback snapshots in the same journal entry. Deletion
detaches rather than deletes wires. Clipboard internal links remap; external links
detach even in the same document, avoiding references to originals after copying.

Command selection metadata records user intent separately from dependent fallback
updates. Undo of a node edit must not suddenly select all connected wires. Do not
add a second journal or persist selection. Zero-length resolved routes remain
valid links; rendering hides their degenerate heads while formatting preserves
canonical head settings. Shape bodies have predictable pick priority over wires.

The actual #25 has no comments and additionally requires orthogonal routes. The
current request explicitly starts with straight connectors and excludes advanced
routing. Implement only Route::Straight and leave #25 open; no speculative routing
controls, text, PDF saving or sidecar storage are introduced.

## 2026-11-07 — Bounded routing on the existing connector model

Extend Route rather than adding another object/store/controller. Orthogonal
routing considers only attached source/target conservative AABBs, uses transformed
exit directions and deterministic bounded candidates. This intentionally trades
global clearance for predictable local cost; overlapping targets and manually
placed rails may cross interiors. Future obstacle avoidance can replace candidate
generation without replacing endpoints/manual parameters.

Manual curves store endpoint-relative offsets; manual orthogonal rails store a
midpoint-relative coordinate and axis. These choices preserve edits under endpoint
movement and group translation. Curves transform offsets with a selected connector;
orthogonal rails remain document-axis orthogonal (rotation does not rotate them
into diagonal routes). Reset and mode changes are explicit undoable commands.

Keep automatic-anchor Schmitt state through transient routing hints during a
frozen drag; clear on commit/cancel/history. This avoids preview/release side
oscillation without adding artificial pointer lag or mutating document snapshots.

Use adaptive cubic vector flattening with exact tangent heads and the existing
measured-pattern/mesh pipeline. Cache resolved paths to avoid repeated idle curve
flattening. Semantic cubics and route parameters remain available for future PDF
vector emission; the blank PDF codec is unchanged. Labels are explicitly out of
scope in actual issue #25 and do not justify a premature full text system.

## 2026-11-08 — Standalone text with a reusable editing/layout boundary

PR #41 was confirmed merged before branching from main 58a80ad. Actual issue #26
assumes a #24 shape-text core that does not exist. The user explicitly excludes
shape-contained text, so introduce reusable semantic TextContent/TextStyle and
layout/edit functions now, with TextObject as their first host. Do not claim the
shape-text acceptance criterion or close #26 automatically.

Store source/style in immutable shared Arcs so transforms do not clone strings.
Use the existing object store and delta journal rather than egui widgets as data.
Source changes coalesce in bounded chunks; caret/IME/selection remain transient,
and egui handles native/browser text editing and its active-session undoer.

Bundle licensed, unmodified DejaVu faces and Droid CJK instead of relying on
system fonts. Normalize document metrics with the same egui/epaint engine and
unhinted unit-DPI fonts. Map scale-rasterized glyph rows back to those metrics for
stable wraps, caret positions and high-DPI rendering. Future PDF output must embed
fonts/subsets and match this layout; no persistence is added now.

Singleton width edits reflow; group scaling uniformly scales type. Readable text
reflection supersedes the older proposed mirrored-glyph policy: reflect centers,
retain glyph orientation, and preserve explicit rotation. Editing a rotated box
uses a labeled unrotated overlay because egui's interaction transforms lack
rotation. Page fitting clips visible height but preserves all source/edit access.

Actual browser verification caught missing initial IME/caret handoff; initialize
the cursor and request focus after widget creation, with a real-editor separate
press/release regression. Zoom testing caught font-size-dependent wraps; canonical
row mapping fixes that instead of accepting different line breaks at each zoom.


## 2026-11-10 — Rich text extends the existing editor (#26, PR #42)

Continue the still-open feature/editable-text-boxes branch/PR. Retain egui 0.37
TextEdit's caret/IME engine, using its custom TextBuffer and mixed LayoutJob API
rather than replacing the entire editor or switching to plain text while focused.
Source and normalized grapheme-safe runs/paragraphs remain portable semantic data.
Use the canonical Replace journal for rich undo; the framework undoer holds strings
and therefore cannot restore inline formatting safely. Clear that duplicate history.

Fontdb supplies native catalog/weight/style discovery; an egui FontProvider and a
shared face-byte cache serve both normalized and screen fonts without atlas resets
on browser navigation. Keep bundled fallbacks. Browser Local Font Access is limited,
permission-gated and experimental: retain bundled-only web behavior without claiming
cross-browser enumeration. See [MDN Local Font Access](https://developer.mozilla.org/en-US/docs/Web/API/Local_Font_Access_API)
and [fontdb API](https://docs.rs/fontdb/0.24.0/fontdb/struct.Database.html).
Actual native Windows/macOS font and physical IME behavior remain unverified here.

Freeze sources/ranges for reversible font previews; commit only on confirmation.
Reuse the persistent captured-source resize protocol for eight local handles.
Reflow defaults to natural text; corner Scale preserves proportions, while edges
reflow. Separate run, paragraph and container styles for future reuse in shapes.
Rich session paste is supported; HTML/RTF clipboard interchange is not implemented.
No PDF persistence/schema changes or new text hosts are part of this decision.

## M1.9 — Host rich text directly on Shape

`Shape` owns optional `ShapeText` containing the shared `TextContent` and
vertical alignment. Use the existing TextSession through a temporary editor
adapter carrying the same stable Shape ID; updates patch Shape content only.
This avoids a second editor and avoids child objects that would need separate
selection, movement, clipboard, and connector synchronization. Geometry-derived
safe regions provide initial wrapping for closed shapes; render clipping plus an
overflow marker preserves content when it does not fit. Known tradeoff: the
existing editing overlay remains unrotated, while committed rendering follows
shape rotation. This does not alter persistence or PDF formats.


## 2026-11-10 — Correct standalone text scope and retain formatting selection

The user clarified that “Block/Box” meant justified alignment. Standalone formatting
is now exactly Text | Paragraph. Remove decorative text-box styling; retain only
invisible layout bounds, eight grips and Reflow/Scale. A strict compatibility reader
consumes the known legacy box_style decoration fields and keeps resize; new data
writes TextLayout only. No PDF format change or Shape + Text implementation.

Source inspection of egui 0.37 found two relevant contracts: unfocused TextEdit
collapses its widget selection, and default justify may distribute per-letter
spacing. Keep one authoritative TextSession CCursorRange, synchronize/rehydrate
the widget adapter, suspend editor input during controls, and paint inactive
selection from that same galley. Font previews derive the range from the suspended
session instead of a second snapshot. Use word-gap-only canonical glyph expansion
for justification, with final/single-word rows left natural. Caret, decoration and
screen geometry share the result. These choices supersede the decorative Box scope
in the preceding entry; future shape text remains a distinct host.

## 2026-11-11 — M1.11 containers own IDs, descendants retain world geometry

Add Group to the established CanvasObject snapshot protocol with ordered immediate
child IDs and default-false locks on every actual object variant. Keep world-space
child placements instead of introducing another affine transform hierarchy. This
reuses the frozen common-delta drag and relationship-aware connector pipeline,
avoids double-transforming attachments, preserves editable raw content and allows
ungrouping without numerical decomposition. Tradeoff: a group transform replaces
its affected descendants at commit; derived bounds/forest order normalize once per
command. It does not rebuild the hierarchy during pointer sampling.

A forest validator rejects cycles/missing children/multiple owners/incompatible
surfaces and bounds ancestor depth to 64. Canonical postorder blocks provide
contiguous group stacking; ordered immediate child IDs are authoritative within
groups. Root positions remain in Drawing's existing sequence. Geometry picking
now follows that same order, superseding type-specific shape/text-over-wire
priority. Scoped editing is transient, one double-click per nesting boundary;
text starts on the next double-click inside the group. Escape unwinds text first.

Locks protect both direct edits and ancestor transform/delete operations; ungroup
preserves locked descendants without moving/modifying them. Explicit geometric
right-click Unlock targets the outermost locked ancestor and never clears nested
locks. Clipboard keeps individual locks, remaps the forest and internal links,
and detaches external targets. Existing Replace history restores organization and
connector fallbacks atomically. No PDF, sidecar, alignment or snapping is added.
The requested GitHub issue was absent from the repository's open/closed issue list;
the user confirmed no issue reference is needed. Implementation follows the
supplied task specification without creating an issue or adding a Fixes reference.

## 2026-11-11 — M1.12 snap a frozen proposal, not the previous preview

Keep the existing drag/resize owners and immutable sources. Capture document-space
sibling bounds once at gesture start, including locked references; use sorted
axis-feature ranges and bounded neighbor searches rather than new per-frame
geometry scans. Independent axis latches acquire at 4/8/12 screen points and release
at 1.5×, with stable ID/feature tie order. Alt bypass clears latches without changing
selection or persistent settings. Guide records are ephemeral painter data.

Use AABBs for meaningful object edges/centers and actual unequal-size gaps. Group
bounds for alignment omit derived connector paths, which may stretch to external
objects. Restrict equal-spacing discovery to straddling neighbors with overlapping
perpendicular projections and bounded nearby searches; global layout is out of
scope. Explicit commands use collective eligible bounds and pin distribution
extremes, rejecting insufficient space atomically. Locks exclude modification,
including locked descendants; scopes never spill out of the active group/page.

Retain intrinsic opposite-anchor resizing and text Reflow/Scale. Rotated hosts
snap the world grip; one-degree-of-freedom resizing projects only achievable
corrections and bounds the actual screen displacement to avoid near-parallel rail
amplification. Final measured/page-constrained geometry can reject a guide.

Different root deltas share one Replace transaction and connector reverse-index
resolution. Container-owned wires keep external attachments while direct wire
drags/copies retain their documented detach policies. Schema 7 stores only device
snapping defaults; per-editor controls, grid display, latches and guides remain
session state. The dot grid and snapping share document origin/spacing while
visibility stays independent. No PDF persistence or constraint/layout solver.

## 2026-11-12 — M1.13 use LaTeX-Rust math vectors

Use `latex-rust` 3.0.3 with bundled STIX Two Math for standalone formula objects.
It parses a useful math-mode LaTeX subset into TeX-style layout and vector geometry
without system TeX, shell, network, or platform-specific MathML. Preserve source as
canonical document data; keep layout metadata and cached shapes derived. Source is
limited to 16 KiB/128 tokens and parser depth 32. Invalid drafts retain source and
the prior valid preview. Current rendering is synchronous and bounded, not a worker;
measure responsiveness before raising limits or claiming large-input responsiveness.

Accepted cost: upstream egui output is 0.36.2, so XiToc's 0.37 adapter converts
vector shapes and includes a duplicate egui version. Upstream 3.0.3 requires Rust
1.99 (the workspace MSRV is raised accordingly). The license/font/alternatives and
platform gate are detailed in `FORMULA_RENDERER_EVALUATION.md`. No PDF writer change
is included; M2 must embed both editable source/state and visible formula graphics in
the canonical single PDF. Inline formulas remain a future extension of the same
renderer and baseline-bearing object geometry.

## 2026-11-13 — Retain MATH layout, replace formula display adapter

Inspection showed STIX/OpenType MATH was already used correctly; the quality defect
came from raw non-antialiased glyph meshes and fixed eight-step outline flattening
in the upstream egui adapter. Retain latex-rust 3.0.3 parser/layout; use its original
SVG outlines plus resvg 0.50.0 physical-resolution antialiased textures. This removes
the duplicate egui version. Texture density includes camera zoom, object resizing
and DPI, bucketed to avoid frame-by-frame rerenders. Bounded raster memory is a
tradeoff against arbitrary extreme magnification; original SVG remains vector.
Latin Modern Math is deferred until engine/glyph fixtures support another preset.
Font OFL and upstream notices are included under assets/licenses.

Preambles/postambles are explicitly math-only custom commands and math wrappers,
not full TeX compilation. Unsupported commands (including unused macro bodies)
return errors. Global Preferences reuse existing local persistence; document
serde fields and effective global snapshots use the shared undo lifecycle. Global
Apply preflights every open document, avoiding partial changes. Each document's
undo restores its captured effective settings without rewriting global preferences.
No sidecars or PDF persistence are added; the blank codec rejects nondefault fields.
See LATEX_CONFIGURATION.md for supported syntax/order/limits and the renderer
evaluation for source evidence and alternatives.

## 2026-11-13 — Computer Modern mathematical typography

At the user's request, replace the selected STIX face with New Computer Modern Math
Regular, a Computer Modern OpenType MATH font supported by `MathFont::from_bytes`.
Keep SVG outlines, physical-resolution texture caching and formula semantics.
Bundle the unmodified font and GUST/LPPL attribution; upstream package license
exceptions for other text faces do not apply to this math face. Migrate saved
STIX preset IDs to Computer Modern and use it for unavailable-preset fallback.

## 2026-11-13 — Latin Modern Math selection

The user changed the requested math font to Latin Modern Math. Bundle the official
1.959 OpenType face and its GUST/LPPL attribution, replacing New Computer Modern.
Use the existing `MathFont::from_bytes`/SVG renderer and high-resolution cache.
Migrate both earlier preset names to `latin-modern-math` without changing source
or other preferences. This is a font-resource change, with no PDF persistence.

## M1.14 — Immutable image resources and transient interchange

Use SHA-256 IDs and Arc-owned original-byte ImageAssets, interned through a weak
Drawing registry. This retains assets exactly as long as live/history/clipboard
snapshots need them, shares large bytes through transforms/copy, and avoids source
path dependencies. Object snapshots carry resource handles today; future M2 writes
a deduplicated resource table, as version-2 image clipboard interchange already
does. GPU textures are independently disposable derived state, excluded from serde.
Image-rs 0.25.10 already exists in native dependencies; enable its PNG/JPEG/WebP
codecs portably instead of adding platform-specific image semantics. Strict size,
pixel and retained-asset caps bound memory; a 2048-side display cap can soften
extreme enlargements while originals stay intact. Native decoding uses workers;
WASM initially uses bounded synchronous decoding after asynchronous file reads.
No guarantee of zero browser pause for maximum-size first imports is claimed.

### Group rotation orientation (#51)

Groups keep an orientation angle alongside their hierarchy. Descendant geometry
remains in world coordinates, so existing picking, rendering and connector
routing continue to consume the same placements. The angle allows the group
to reset independently of child-local angles and participates in snapshot
undo, redo and clipboard interchange. Older snapshots start at zero.

### Oriented editing frames (#51)

Editing frames use local geometry and its Placement. A group's stored orientation and reflection flags
define the frame basis, and the selected descendants' projected local corners
define its extents. The frame is derived transiently and journal entries retain
the source objects and group angle. The world AABB remains available for spatial
queries. Rendering and hit testing share the frame so the grip and outline
agree before and after committing a transform.

The interaction review used Figma's common-center rotation, Illustrator's
oriented transform box, draw.io's shared group handle and Inkscape's direct
side and corner scaling. XiToc keeps its top-center ring and its existing
double-click rotation reset. [Figma](https://help.figma.com/hc/en-us/articles/360039956914-Adjust-alignment-rotation-position-and-dimensions), [Illustrator](https://helpx.adobe.com/illustrator/desktop/manage-objects/reshape-transform-objects/transform-objects.html), [draw.io](https://www.drawio.com/docs/manual/shapes/shape-rotate/), [Inkscape](https://inkscape-manuals.readthedocs.io/en/latest/selector-tool.html).

## Shared binary resources and explicit file opening (#53)

Both image and attachment snapshots own references to shared immutable bytes.
Names live on attachment cards so content deduplication cannot rename another
card. The weak registry limits retained assets while allowing snapshots to
control lifetime. Clipboard v3 deduplicates mixed content and validates the
bytes by hash before resolving references.

Native opens dispatch only known extensions with expected signatures or
validated plain text. Executables, scripts and unrecognized content are
export-only. This policy also applies to names or content received via the
clipboard. The launcher passes generated paths as arguments to the platform
association API. Native extraction creates randomly named private directories
under XiToc's user storage. Opened copies remain available for seven days and
are eligible for cleanup on a later Open, including after a crash or restart.
At most 64 recent extraction directories are allowed. Save As publishes
complete bytes without overwriting an existing destination. Browser downloads
use the existing File dialog bridge. External edits never update the embedded
bytes. Magnetic attachment targets still require a connector host generalization.

## M1.15 — Composite transparent ink per stroke (#55)

Use a vector union and triangulation of existing round or flat nib outlines
for translucent ink. Joined strips alone still blend twice at self-crossings.
A per-stroke union makes coverage independent of segment overlap and works in
the same egui mesh pipeline on desktop and WASM. It also avoids allocating
offscreen textures. Phase 2 retains tile-local coverage for ordinary drawing. Stable meshes retain coverage for color and opacity
updates, and ordinary opaque round ink keeps the chunked fast path. Future PDF
export needs the same single-fill or isolated per-stroke transparency semantics.

## Keep thick ink reduction in the view mesh (#57)

Use a per-chunk screen-space error bound on the swept disks, with both center
and radius error contributing to the same 0.2 physical-pixel budget. This
bounds the silhouette approximation across zoom and preserves exact raw
samples, smoothing and pressure for the model and hit/erase queries. Cache
bounds alongside the mesh and invalidate both together. The CPU profile showed
final mesh assembly as the dominant opaque cost. The renderer continues using
egui meshes and its native and WebAssembly backend.


## Bound translucent geometry updates to affected view tiles (#57)

Use tile-local polygon unions through the existing epaint/Glow pipeline.
Stable coverage joins with a short, mutable smoothing tail. This preserves
self-overlap, holes and pressure without a frame-sized mask or a second
graphics backend. Clip triangles to the tile before submission so egui can batch them
under one canvas scissor. The alternative GPU coverage layer would require
persistent intermediate targets, blend-state management and resource
lifecycle work on both OpenGL and WebGL. Revisit that option if measured GPU
or upload cost dominates after the CPU union reduction.

## File-backed listings use the shared binary snapshot (#64)

A listing uses the file-backed snapshot and its existing bounds, asset lifetime,
clipboard table and history, with a separate semantic type and rendering branch.
There were no persisted or merged editable code blocks to migrate. A read-only
inspector lets the app use egui selection without introducing an editor model.

Use `two-face` with default features disabled and `syntect-fancy` enabled.
Syntect's default grammar bundle is smaller but lacks TypeScript. The two-face
bundle supplies the required grammars, using a portable pure-Rust regex engine
instead of Oniguruma. Only grammar loading and parsing are enabled; XiToc owns
the style palettes. A new parser or per-language native grammar dependency
would increase maintenance or complicate WASM. The crate is dual MIT/Apache-2.0
and includes acknowledgments for bundled grammars. Listing directives are
validated locally and never passed to math rendering or an external compiler.

## Scientific Code Listings

Use one transactional configuration modal and snapshot effective appearance per listing. Native source synchronization reconciles the live object outside history and polls only process-approved paths. Content measurement establishes the oriented frame and page overflow scroll extent. The existing two-face/Syntect dependency remains unchanged.

## Native coordinate data and vector plots (#63)

A native semantic graph supports direct axes, plot and domain editing, common
canvas transforms, and independent vector PDF output later. A rendered TikZ
image would lose editable mathematical structure and complicate WASM. Use a
small numerical grammar and orthographic wireframes with bounded adaptive
sampling. All coordinate labels use the bundled Latin Modern Math equation
renderer, including custom and numeric labels. Origin zero is a tick-positioned
label, not an independent node. A bounded editable TikZ-inspired source subset
is stored with the structured model and parsed locally without TeX.
General-purpose TikZ and PGFPlots compatibility remain out of scope.

## Native Linux window decorations

Keep eframe's X11 and Wayland backends enabled, while adding a Linux-targeted
direct winit 0.30.13 dependency solely for `wayland-csd-adwaita`. XiToc disables
eframe defaults, which otherwise leaves this winit feature out. Do not restore
all winit defaults or force X11. Native startup explicitly sets title, app id,
normal decorations, resizability and the XiToc icon; WASM startup stays separate.
The compositor still controls server-side decorations and theme details.

## Integrated Linux header and secondary viewports (#68)

Use XiToc's existing visual tokens to draw the Linux header and send native
viewport commands. The fixed right-hand order follows the requested Ubuntu
layout. System color preference is optional and uses the theme reported by
eframe. Dialog creation uses immediate viewports because the editor already
owns mutable drafts and history. Deferred viewports would require shared state
and a separate command path. Immediate dialogs can repaint their parent when
input changes. Modality is enforced in the application. Desktop placement and
focus requests are subject to compositor policy.

## Whiteboard paint uses the existing bounds hierarchy (#72)

Reuse the document-space object index already used for interaction. A revision
updates bounds and a viewport query collects paint candidates in document
stacking order. Keep the conservative traversal for provisional transforms.
Translate cached screen-space mesh submissions at fixed scale and DPI. This
removes repeated tessellation without a second rendering backend. Translucent
coverage uses a small viewport margin and rebases when a pan leaves it.

### Keep marker coverage independent of camera overscan

Reuse tiles while they cover the visible part of the stroke. Compact completed
markers arriving without live tiles can retain one complete union mesh.
This avoids moving a tile grid across a small fixed stroke and avoids copying
vertices discarded during tile clipping. Keep independent ordered alpha layers
and the tiled fallback for long or in-progress geometry.

## Freya preview shell

The [Freya workspace](FREYA_WORKSPACE.md) uses a separate Cargo member. It composes a Freya DockingArea per group with Freya ResizableContainer splits because Freya 0.5.4 does not expose the all-in-one DockingArea splitter state. This keeps persisted tree state in XiToc and leaves PDF storage and the default editor independent.
