# Architecture

For the current source map and data flow, see [CODEBASE_GUIDE.md](CODEBASE_GUIDE.md).
[ARCHITECTURE_DECISIONS.md](ARCHITECTURE_DECISIONS.md) records decision evidence;
[DEVELOPMENT_LOG.md](DEVELOPMENT_LOG.md) distinguishes historical milestones.
Sections below retain milestone contracts; later sections supersede earlier scope.

## M1.9 shape text host

Rich text is owned by the shape: `Shape.text` optionally stores `ShapeText`,
which contains shared `TextContent` runs/paragraphs and vertical alignment.
This keeps a labeled shape one canonical canvas object with the same stable ID,
geometry, style, transform, and magnetic connector references. There is no
independently selectable text overlay object.

The existing `TextSession` and rich-text engine are reused through an ephemeral
TextObject adapter carrying the shape's ID and a geometry-derived local text
region. Input and formatting are shared with standalone text, while semantic
updates route back into embedded `ShapeText`. Supported closed shapes use
conservative interior regions for wrapping; layout is clipped and overflow is
visibly marked without deleting or changing content. Horizontal alignment is
paragraph metadata; vertical alignment is shape text metadata (Top/Middle/
Bottom, default Middle). Rotation transforms the rendered text with the shape;
reflection relocates it but does not mirror glyphs. Resizing recalculates layout
from the new available width and leaves each run's font size unchanged.

Shape selection/manipulation remains on the shape object and its connector-aware
transform pipeline. Double-click enters text editing; the adapter's retained
range routes text shortcuts and formatting without changing the canonical ID.
Shape fill/border controls stay separate from Text/Paragraph character controls.
This in-memory model is reusable for future shape-like text hosts. It does not
change the PDF payload or claim text persistence across restart.

## Start simple
The egui editor is one binary crate with flat source modules (no `lib.rs` or
`domain/` directory). The [Freya workspace shell](FREYA_WORKSPACE.md) is a
separate Cargo member. The following tree is an original proposed organization,
not the current filesystem layout; consult CODEBASE_GUIDE for actual modules:

```
src/
  main.rs                # native + WASM bootstrap
  lib.rs                 # shared exports
  app.rs                 # eframe Application
  domain/{mod.rs,document.rs,object.rs,commands.rs}
  canvas/{mod.rs,view.rs,input.rs,render.rs}
  ui/{mod.rs,explorer.rs,toolbar.rs,editor.rs}
  pdf/{mod.rs,encode.rs,decode.rs}
  storage/{mod.rs,native.rs,web.rs}
```

## Dependencies
- egui/eframe 0.37 or same-family compatible verified versions, with supported renderer.
- serde + serde_json: versioned editable document representation.
- pdf-writer generates blank PDF pages/embedded file objects; lopdf is the implemented reader (default features disabled, wasm_js enabled). Visible handwriting serialization remains M2.
- web-sys/wasm-bindgen for browser file APIs; JS interop only at the boundary.
- Use egui tree widgets or small internal recursive tree; adopt third-party tree crate only after checking compatibility with current egui release.

## Boundaries
`domain` has no dependency on egui, filesystem, browser APIs or PDF mechanics. `canvas` draws from domain types and maps logical to viewport coordinates. `pdf` encodes/decodes domain into a single valid PDF. `storage` reads and writes bytes by user-granted handles/paths; UI is agnostic to platform.

## M0.5 implementation boundaries
- `document.rs`: serde schema, UUID identity, `DocumentKind`, immutable `Layout`,
  page geometry and whiteboard viewport/grid settings. No egui, filesystem or
  browser types. `Location` is a separate string locator; moving a PDF changes
  that locator, never the semantic data embedded in the file.
- `pdf.rs`: in-memory blank-document writer (`pdf-writer`) and reader (`lopdf`,
  without native-only defaults). PDF 1.7 attachment name trees carry the payload.
  Input is limited to 16 MiB, decoded payload to 64 KiB, parser stream inflation
  to 16 MiB and attachment traversal to 16 levels/256 nodes. Unsupported or
  malformed metadata is an error, not a silent fallback or rewrite.
- `storage/mod.rs`: shared Explorer tree and loaded-document result types.
  `storage/native.rs`: user-selected workspace capability (`cap-std`), bounded
  real-folder scans, no symlink following or traversal escape, atomic no-clobber
  blank-file creation with synced temporary bytes. IO is triggered only by user
  actions, not per frame. Scans are synchronous and bounded to 4096 entries/32
  directory levels; large workspaces can pause during Open/Refresh. Filesystems
  without hard-link support fail safely instead of falling back to partial writes.
- `storage/web.rs`: explicit browser file import and download export, with file
  size checks before reading. The export callback only confirms dialog closure (including cancel), never
  verified permanent storage. The original imported PDF bytes are retained for export;
  unfamiliar PDFs are never reconstructed or silently converted.
- `editor.rs`: common editor initialized from document layout; page geometry and
  whiteboard camera affect presentation and navigation only. World coordinates
  stay f64; only local offsets become screen f32. No type setter/conversion tool.
- `app.rs`: application state and action coordination, clear read-only/error
  state. Closing a tab does not delete a file. Browser session bytes survive tab
  closure but not reload. Desktop files are reread from their real location. Refresh follows uniquely
  matched native UUIDs after external moves, updates tab locators, and closes
  missing/ambiguous/unreadable tabs. Original PDF bytes are shared across browser
  cache/tabs rather than duplicating each imported byte buffer.

## Core state
`DocumentData { schema_version, document_id, layout }`, with a tagged `Layout`:
`Page { pages }` or `Whiteboard { viewport, grid }`. `DocumentKind` is derived from
that layout, so kind and editor settings cannot disagree. `Document` wraps data,
a file locator and a read-only/external marker. The M0.5 schema permits only one
blank A4 page (or a whiteboard fallback); future object fields/expanded schema
must be versioned deliberately. No objects are flattened or serialized into PDFs yet.

Stroke and the shared object protocol are implemented in memory (see M1/M1.4 below).
Text, Shape, Image and other semantic content variants remain future work.
Keep stable IDs, logical f64 coordinates, command-based undo and one rendering
pipeline. Camera changes in M0.5 are session-only; future trusted-model saves
must serialize the current editor snapshot together with visible PDF graphics.

## Storage lifecycle: implemented and planned
Currently, opening a native workspace scans real folders/PDFs. Creation publishes
blank PDFs; loading retains original bytes and starts an in-memory Drawing.
Editing marks ink dirty but does not save it. Web uses explicit import/export
fallback, with no directory handles. Dirty export is blocked.

M2 must serialize editable objects plus matching visible graphics in the same PDF
and implement safe updates; future browser directory support needs explicit
permission. Never claim permanent save merely from browser dialog completion.

## Build constraint
Make native and WASM compile from the first milestone. If a library is native-only, hide it behind target-specific modules, not behind a broken compile path.

## M0.6 UI boundaries

`ui/style.rs` centralizes light/dark tokens; `ui/icons.rs` paints original vector
icons. `chrome`, `explorer`, `tabs`, `toolbar` and `dialog` are small presentation
components. They return actions; IO and document creation remain coordinated by
`app.rs`. The app assembles panels instead of one large rendering function.
`editor.rs` remains the shared metadata-driven renderer/navigation controller.
Theme and Explorer visibility are application preferences as of M1.1; the
Whiteboard grid toggle remains session-only UI state. No domain, PDF payload, canonical storage or save lifecycle changes.
Follow `UI_DESIGN.md` for dimensions, palette, interaction and responsiveness.

## M1 drawing boundaries

`drawing.rs` is independent of egui, storage and PDF mechanics. `Stroke` contains
its stable UUID, owning document UUID, `Surface::Page(index)` or `Surface::Canvas`,
ordered `InkPoint { position: [f64; 2], pressure }`, RGBA color and width. Coordinates
and widths are PDF points (72/inch); A4 geometry converts explicitly from mm.
Pressure is now optional (see #15 below); unavailable input uses constant width. Stroke types derive serde
for future integration, but are not written as a new format or added to schema 1.

Each opened editor owns a `Drawing` with immutable owner/layout, strokes and a
command journal. Insert and Erase commands store affected objects/original indices
using shared references, not whole-document snapshots. Undo reverts; redo reapplies;
a new command truncates the redo branch. One swept eraser gesture commits one
command, restoring erased stroke identity and stacking order on undo. Future
shape/text commands can extend this journal. Dirty means current ink differs from
the blank persisted baseline; undoing/erasing all ink returns to that baseline.

`canvas.rs` is the common input/rendering controller, called with a surface and
f64 `Transform`. It consumes ordered egui pointer samples once per surface/frame,
keeps an active gesture separate from committed strokes, captures pen style at
pointer-down, and finalizes on release, lost focus, view changes or tab changes.
A4 excursions end at the edge and do not bridge margins. Both layouts use the same
controller, smoothing, eraser tests and rounded renderer. Logical coordinates are
independent of DPI; only local screen positions become f32. Quadratic midpoint
interpolation stays within the samples' convex hull; raw samples remain editable.
Logical paths and anti-aliased meshes cache completed strokes by view transform/DPI;
eraser hit tests use the same smoothed path plus stroke radius. Meshes for erased
or abandoned strokes are released; history retains semantic objects for undo.

`editor.rs` supplies page-local transforms/scrolling or Whiteboard camera
transforms/panning. It never changes document kind. `app.rs` guards destructive
navigation: dirty-tab close/workspace change/native quit require confirmation;
external refresh/open preserves dirty tabs even when the source disappears or
changes. `index.html` uses the Rust-maintained dirty flag for browser beforeunload.
Browser/OS forced termination can bypass warnings; no crash recovery exists yet.

M1 deliberately leaves `DocumentData`'s blank schema and `pdf.rs` unchanged. PDF
export of dirty tabs is blocked rather than exporting stale blank bytes. M2 must
version a complete document snapshot, write conventional visible ink plus matching
embedded edit data, and implement safe writes/round trips and a saved revision.

## M1.1 eraser performance

`eraser_index.rs` maintains a balanced bounds hierarchy over immutable strokes,
keyed by the drawing's committed revision. The first eraser sample after an edit
rebuilds it; subsequent samples query swept document-space bounds without query
allocations. Raw-point bounds conservatively contain the smoothed path and include
ink half-width. Only candidates reach cached smoothed-path intersection tests;
already-erased IDs are skipped. Segment clipping against expanded bounds keeps
long diagonal sweeps from selecting their entire bounding rectangle. Segment bounds reject distant geometry before
distance calculations. The screen-space eraser radius still divides by zoom.

Movement changes only the gesture's ID set; the document/history changes once on
release. Erase/redo compacts the stroke vector once and undo merges backwards once,
preserving identity and stacking order with shared stroke references. Empty erase
gestures do not scan history or prune caches. Existing completed-stroke meshes stay
cached during erasing; pointer movement does not invalidate their transform/DPI.
The hierarchy is transient, shared by both layouts and targets; no PDF/schema or
partial-erasing behavior changes. Future partial erasing should reuse this broad
phase and invalidate the committed revision when replacing stroke geometry.

## M1.1 application preferences (#6)

`settings.rs` owns versioned, validated `Preferences` and `DrawingPreferences`,
separate from `DocumentData`. `ui/settings.rs` owns modal presentation/navigation.
`ui/drawing_controls.rs` shares the existing Ink controls with Drawing defaults.
The app owns all application preferences and initializes each opened editor's
pen style/eraser radius from defaults. Existing tabs keep their tool selections;
input navigation preferences apply on every editor frame. Document/PDF schemas
and the current rendering interpolation remain unchanged.

Enable eframe's built-in persistence feature. Startup reads JSON from the
`XiToc/preferences` key in `CreationContext::storage`. Desktop eframe stores it
inside its app.ron in the OS application-data directory; web uses same-origin
localStorage. Changes debounce for 500 ms or flush on dialog close; eframe's
save hook also saves on normal shutdown/periodic autosave. Generic egui memory
persistence is disabled. No workspace paths, document contents or ink are stored.
The browser read-back check detects blocked/quota-failed writes; native disk
failures are reported by eframe's logging (its Storage trait has no write Result).
Forced termination may interrupt a pending write. Clearing browser site data
removes preferences. Unknown/malformed versions use defaults with a warning and
remain untouched until the user explicitly changes a preference.

Smoothing strength, eraser modes and pressure are implemented in #12/#13/#15
below, with typed preferences, validation/defaults and explicit schema migrations.
Add behavior and effective controls together. New smoothing algorithms must share
renderer/eraser geometry. Changing the preset smoothing setting affects future
strokes only; it must not invalidate or change existing captured stroke geometry.

## M1.1 configurable smoothing (#12)

`Stroke` retains raw `InkPoint` samples, pressure, identity, surface and style.
A serde-defaulted `Smoothing` field records `Legacy` (the original M1 midpoint
path) or `AdaptiveV1 { strength }` (0–100). Missing stroke metadata selects Legacy,
so old semantic stroke JSON does not change appearance. New controller strokes
capture AdaptiveV1 at pointer-down. `Stroke::path()` deterministically reconstructs
the render/hit-test polyline from raw input and this versioned metadata. Enable
serde_json's float_roundtrip feature so arbitrary f64 input coordinates survive
semantic JSON round trips exactly. This does not enable PDF ink persistence.

`smoothing.rs` uses a local convex three-point filter followed by trimmed quadratic
Bézier joins. Strength increases both filtering and curve trimming; 0 returns the
original polyline exactly. Turn-angle adaptation fades both operations to zero
at 75 degrees, retaining intentional corners/reversals and small sharp hooks.
First/last points always remain exact. Calculations use relative f64 document
coordinates, independent of zoom, DPI and camera. Convex combinations keep the
path within raw input bounds, preserving A4 clipping and the eraser bounds index.
Raw pressure samples remain untouched; #15 interpolates derived force using the
same local smoothing weights.

The approach draws on quadratic corner-cutting rather than a temporal low-pass
filter. Background: [Chaikin/quadratic spline notes](https://www.cs.unc.edu/~dm/UNC/COMP258/LECTURES/Chaikins-Algorithm.pdf).
We also evaluated the [1€ filter](https://gery.casiez.net/publications/CHI2012-casiez.pdf),
which trades jitter against temporal lag; spatial local processing fits the
current ordered position-only input without inventing per-sample timestamps.
Our angle adaptation and prefilter are application choices, not a claim to
implement the unmodified Chaikin subdivision algorithm.

`Preview` retains per-vertex path offsets. Appending a sample revises at most the
previous three vertices plus new input; unchanged input does no geometry work.
The current pointer point is always visible while only the trailing geometry
settles as samples arrive. Release uses exactly the same path, with no new fitting
pass. Paths/meshes are cached for committed strokes. Mesh chunks cover 128 path
segments with shared endpoint caps drawn once; only changed trailing chunks are
retessellated during drawing. Stable chunks reuse Arc meshes; the completed cache
is retained at release. View/DPI changes invalidate mesh coordinates, not stroke
geometry. The eraser pipeline/index/radius/history semantics are unchanged and
consume the same per-stroke path as rendering.

Preferences schema 2 adds `drawing.smoothing_strength` (50 by default), migrates
schema 1 with the new default while preserving other preferences, and keeps the
existing eframe storage mechanisms. It applies to every open tab's next stroke;
changing it never invalidates existing geometry. M2 must version the PDF payload
separately and preserve raw points plus processing metadata (or exact generated
vectors) alongside matching visible PDF graphics. Unknown future smoothing
algorithms must not be silently reinterpreted. No note sidecars are introduced.

## M1.1 vector partial erasing (#13)

`EraserMode` selects Stroke (default) or Partial. The toolbar passes the shared
application preference into the current canvas; changing it finalizes the old
gesture. Each eraser gesture captures its mode. Preferences schema 3 adds
`drawing.eraser_mode`, migrates schema 1/2 to Stroke and retains smoothing/style
settings. Existing radius defaults and per-tab Ink controls are reused.

`partial_erase.rs` analytically clips each candidate rendered centerline segment
against the swept eraser capsule: two disks and their connecting oriented strip.
The hit radius is screen radius / view scale + ink width / 2. Calculations use
relative f64 document coordinates. The same `Stroke::path()`/cached geometry is
used for rendering, whole-stroke detection and partial clipping. Scalar intervals
(segment index + local parameter) represent erased portions. Adjacent/overlapping
cuts merge; zero-length tangencies do not split vectors. One continuous retained
range yields one fragment, not one object per input point or pointer event.

The document BVH from #14 stays unchanged for whole-stroke queries. Partial
candidates lazily receive a temporary immutable BVH over blocks of 16 rendered
segments, reusing the existing bounds hierarchy/segment-clipping broad phase.
Queries visit local blocks; merged cuts avoid redoing already erased geometry.
No document mutation/index rebuild or fragment UUID creation occurs on movement.
Preview caches only changed 128-segment mesh chunks and reuses untouched original
meshes; even empty erased chunks are cached. Temporary indexes/preview meshes are
released with the gesture. Extremely dense overlapping content still requires
processing its genuine local candidates. Initial path-block indexing is linear
in rendered points plus hierarchy setup; commits and first fragment rendering
scale with affected geometry, not just the pointer sample count.

On release, `Drawing::replace_partial` validates all replacements and commits one
Replace command. It stores only original/fragment Arc objects with their old/new
indices. Apply/undo use linear compaction/backwards merging and preserve stacking
order; invalid replacements leave data/history untouched. Each surviving piece
gets a new UUID at commit, retained across redo. Untouched IDs remain unchanged;
undo restores the original IDs and raw smoothing data. New IDs also ensure that
old/new geometry cannot collide in render caches keyed by stroke identity.

Survivors use `Smoothing::PolylineV1`: their points are the exact retained rendered
polyline vertices plus analytic cut endpoints. They are not smoothed a second
time. Color, width, document/surface identity and vector editability are retained.
Missing/uniform force uses a constant pressure map. #15 now interpolates adaptive
pressure with the spatial smoothing weights; legacy ink retains the original
normalized-arc-length mapping. Cut endpoints interpolate matching path pressure. M2 must version/serialize these explicit vectors and
processing tags in the same PDF as their visible graphics. The blank schema,
canonical PDF storage and unsaved-ink guards remain unchanged.

## M1.1 pressure input and geometry (#15)

`InkPoint.pressure: Option<f32>` distinguishes absent force from normalized
measurements, including a real zero. Finite device values clamp to [0,1]; invalid
values become None. Old numeric sample JSON still decodes; missing/null values
mean unavailable. Serde-defaulted `PressureStyle { enabled, strength, minimum }`
captures the response at pointer-down. Missing style defaults to disabled, keeping
old constant-width strokes unchanged. Preferences schema 4 migrates versions 1–3.
No document/PDF schema changes or ink persistence are introduced.

Width is nominal width times `1 - strength * (1 - minimum) * (1 - pressure)`
(percent settings converted to fractions). Missing force always gives nominal
width. Raw points stay editable. Adaptive smoothing applies identical convex
weights to positions and pressure, updating only the bounded trailing geometry;
preview and release agree. Partial fragments contain explicit interpolated force
and captured style, preserving width through subsequent cuts and history.

Cached paths retain corresponding force samples. Variable rendering uses the
external tangents of adjacent round disks and round joins/caps, in document
coordinates before the view transform. Constant-width input retains the existing
line renderer. Mesh chunk caching, document bounds hierarchy and path-block
partial-erasing index remain in use. Maximum nominal width bounds are conservative;
pressure narrow-phase clipping solves piecewise quadratics with local radii, no
per-segment heap allocation. Completed geometry and idle previews remain cached.

Native egui-winit 0.37 forwards winit normalized/calibrated touch force before its
emulated primary-pointer event. The controller pairs the first contact's force
with the existing pointer stream and ignores secondary contacts for ink force.
No force is inferred from mouse movement, zoom or DPI. See PRESSURE_INPUT.md for
backend investigation and limitations.

`web_pressure.rs` is a small wasm-bindgen inline-JS boundary using existing
dependencies. Primary pen PointerEvents are captured, queued in order, and injected
through eframe's raw-input hook as force plus primary-pointer events. Pointer
capture retains off-canvas releases; cancellation/focus loss finishes safely.
A page-lifetime Rust callback requests repaint when pen samples arrive.
Preventing default on pen-down suppresses duplicate compatibility mouse input;
ordinary mouse/finger events remain on eframe's path.
Browser CSS positions divide by egui's UI zoom, matching eframe's coordinates.

## M1.3 top toolbar, pen types and preset library

This supersedes the earlier bottom-palette UI slice. The 40-point toolbar remains
directly below tabs. `pen.rs` contains UI-independent PenType, PenStyle, PenPreset
and Presets with stable UUIDs, bounded validation and library lifecycle operations.
Only Monoline, Pressure and Highlighter are implemented. `Canvas::apply_pen`
projects the selected style into transient controller fields; strokes capture
pen type, RGBA opacity, width, smoothing and effective pressure at pointer-down.
Partial fragments retain type/style and exact undo/redo snapshots.

Preferences schema 5 replaces independent live ink defaults with a single preset
library (selected ID and ordered entries), retaining eraser defaults/mode. Versions
1–4 migrate through a private decoder-only legacy structure; original style is
preserved in a stable-ID Migrated pen. No parallel legacy settings state survives.
Settings and top-toolbar popovers share the same preset widgets/state. Registry
validation rejects duplicates, missing defaults/selection, unsupported pen types,
out-of-range/nonfinite values and oversized names/libraries. Local preferences
are bounded to 64 KiB; note content is never included. Unsupported preferences are
preserved by the existing app guard until an explicit user change.

Opaque ink keeps round caps and joins. Each view mesh chunk simplifies the
derived opaque sweep within 0.2 physical pixels of combined center and pressure
radius error. Raw samples and the full hit/erase path stay canonical to their
respective layers. Cached screen bounds reject offscreen chunks before egui
assembles the visible mesh. Translucent and flat-nib
ink use a union of per-stroke vector outlines with a separately triangulated
antialias fringe. A self-crossing belongs to that stroke's coverage once.
Independent strokes composite in object order.

The blank PDF codec/schema and save lifecycle are unchanged; ink remains in
memory until M2. M2 must serialize semantic pen types and style snapshots together
with matching visible transparency/pressure geometry. No preset lookup may be
required to reopen ink. See `CREATIVE_TOOLS.md` for remaining object dependencies.

## M1.4 selection contract (settled before implementation)

`object.rs` defines the shared CanvasObject protocol (stable ID, document/surface
ownership, local bounds, placement and world bounds), ObjectBounds and a validated
f64 uniform placement transform. Stroke implements this protocol without adding
unimplemented content variants. The existing ordered stroke collection is the
initial object-store adapter: its sequence remains the single z-order authority.
Future Shape/Text/Formula/Connector/Image variants implement this same protocol
and enter the same command, selection and rendering dispatch, not a second editor.

Placements map immutable raw document-point samples into current document space;
positive uniform scale and anchored translation preserve shape/pressure/pen style.
Only proportional corner resizing is offered in M1.4. Raw samples and captured
style are never refit by selection. Committed transforms replace only affected
objects in the shared journal, preserving IDs and order; duplicate/paste insert
fresh IDs in one transaction. Selection/handles/lasso/previews are transient.
Movement preview reuses cached geometry; no per-pointer mutation of the document.
Escape in the canvas cancels a live selection gesture and clears transient IDs,
bounds and outlines in the same frame, so subsequent pointer release cannot
commit it. It creates no command and does not invalidate stroke meshes. Popup
and text-input focus retain priority over canvas shortcuts.

Scope is Surface::Page(index) or Surface::Canvas. Page selections never span
pages or silently change ownership; moving/resizing keeps source centerlines
inside the same A4 surface and paper clips ink edges as before. #11 must migrate
page indexes to stable PageIds before page reordering is introduced; schema 1 is
still blank-only. Whiteboards retain f64 precision far from the origin.

Lasso uses an explicitly closed even-odd polygon, rejects degenerate gestures,
and requires the entire rounded pressure-width stroke envelope to lie strictly
inside it. This conservative envelope includes flat highlighter end caps too;
touching/intersecting strokes are excluded. Segment/edge checks prevent concave
polygons from selecting strokes that leave and re-enter the region. Directional
Rectangle selection adds a separate crossing policy; Lasso retains
strict containment. Rectangle gestures reuse the revision-keyed object index and
cached world paths. Exact rounded/tapered envelope tests live in selection.rs;
UI feedback and mode state remain transient in Canvas, outside saved content.

Clipboard bundles are bounded, versioned, tagged object snapshots, shared within
the current app session; supported system clipboard text carries the same payload.
This is a transient interchange payload, never a native note format or sidecar.
Paste remaps object/document/surface identities and fits the target page; repeated
paste/duplicate offsets are logical document coordinates. Future linked-object
bundles must remap included IDs and detach references to uncopied targets.

On native, menu Paste requests a platform paste event, falling back to the session
bundle. On web, menu Paste uses the session bundle directly because eframe's web
backend does not implement RequestPaste; keyboard DOM paste events accept the
same validated payload. Arbitrary clipboard text does not create canvas objects.

## Unified canvas object foundation (M1.4 follow-up)

`object::CanvasObject` is the UI-independent semantic protocol: UUID identity,
object type, document/surface ownership, local geometry bounds, placement, world
bounds, point hit testing and normalized local-bounds anchors. `ObjectType` and
serde-tagged `ObjectSnapshot` contain only Stroke today; the latter is shared by
clipboard interchange rather than defining a second stroke payload. Future shape,
line/arrow, connector, text, sticky, formula and image milestones add real variants
and dispatch implementations together. No placeholder tools or payloads are added.

`Drawing::objects` exposes objects in canonical back-to-front order and `object`
resolves stable IDs (currently linear lookup; do not call it per sample in a large
selection). The stroke vector remains the sole store and order authority, retaining
existing Arc identity, caches and indexes. When a second content type ships, extend
this store and journal to the tagged content representation; do not create a
parallel collection/order. `set_z_order` journals only the affected interval and
restores exact sequence and object Arcs on undo/redo. Existing insert, erase,
partial replacement and transform transactions remain shared commands.

Placement now supports translation, positive uniform resize and rotation:
`world = position + R(rotation) * scale * (local - origin)`. Radians are measured
in logical coordinates; screen orientation follows the existing view transform.
Composition reanchors at a raw sample for far-origin precision. Rotation is finite,
scale remains bounded to 1e-4..1e4, and inverse mapping preserves local ink.
World AABBs enclose all four transformed local-bound corners. Bounds are
conservative raw-ink envelopes, while narrow-phase hits reuse the existing
pressure-aware vector test moved from the UI into `object.rs`. Cached selection
and erasing call that function directly, avoiding per-frame path reconstruction.
No rotation UI or nonuniform stretch is introduced.

Future connectors can resolve `(ObjectId, normalized local-bounds anchor)` through
`Drawing::object` and `CanvasObject::anchor`, so movement/resize/rotation derive
new endpoint positions without mutating raw geometry. Anchors range from [0,0]
to [1,1], including center [0.5,0.5]; invalid anchors return None. Missing IDs
return None, requiring a deliberate detach/delete policy in the connector task.
No relations, connector object, routing or reactive graph are implemented here.
Page ownership remains explicit Page(index); stable PageId migration is required
before page reordering (#11), as already specified in M1.4.

## M1.4 manipulation interaction contract

Selected handwriting resizes proportionally about the opposite corner. Off-axis
corner movement projects onto the selection diagonal; Shift explicitly constrains
aspect ratio but does not enable anisotropic handwriting distortion. Nominal width
scales by the same positive scalar as the centerline; raw pressure/style/smoothing
remain unchanged. Nonuniform resize belongs to future content types whose geometry
can define that policy (for example boxes), not an implicit elliptical ink nib.

The interactive selection frame retains a local editing rectangle and a
local-to-world placement. The viewport maps its transformed corners into
screen space. World AABBs continue to support culling, indexing, alignment,
and Page Note constraints. Box shapes use their intrinsic dimensions and
local corner and edge grips. Images keep their independent width and height.
Irregular strokes and paths use their local geometry bounds.

A group frame projects each descendant's local editing corners through its
baked world placement and back into the selected group's stored rotation and reflection basis.
Nested children contribute their geometry once. Reroutable connectors do not
extend a frame with other content. Connector-only selections use endpoint
extents. An ungrouped selection uses the bottommost selected root with placement
as its reference orientation. The frame is derived on revision or membership
changes and captured for the duration of a gesture.

The frame's center is the pivot. Its ring extends 24 screen points from the
transformed top midpoint along its outward normal. Rotation, drawing and
connector previews share the captured world-space delta. Only the stem and
ring remain visible while rotating. After release, the oriented outline and
grips return. Collective corner resize follows the original frame diagonal
about the opposite corner. Shift snaps rotation in 15-degree steps. Page Note
constraints retain the last valid preview. Escape discards the gesture.

Double-click resets orientation through the same atomic Drawing transform.
A singleton resets around its visual center. A mixed selection uses the
bottommost selected root with placement as its reference, applying the inverse
angle to the whole selection. Group snapshots carry a serde-defaulted angle.
Descendant placements remain in world coordinates, so the group angle supplies
orientation metadata and composes once when ancestors rotate or flip. Group
reset rotates descendants together, keeping local angular differences and
attachment IDs. Older group snapshots start at zero. The journal retains exact
before and after placements and group metadata.

Cut first captures a validated clipboard bundle and publishes the session fallback;
only a successful copy removes selected objects in one history command. System
clipboard writes have no durable acknowledgement through egui; the bounded session
copy remains available on both platforms. Arrow keys nudge by 1 logical point,
Shift-arrows by 10, constrained to the source page and ignored for text/popover
focus, modified navigation shortcuts and active pointer gestures.

Browser boundary: `index.html` prevents default canvas Ctrl/Cmd+A/D (page select/
bookmark) and native dragstart originating on the canvas. An actual Firefox test
showed native page selection starting a browser drag and swallowing the remaining
move/release stream. Canvas-only handlers preserve the eframe text agent's native
shortcuts, clipboard events and incoming external-file drops. Logical document
axes are screen-oriented (positive Y downward); positive handle rotation appears
clockwise, with units remaining PDF points independently of the view.


## M1.4 — Reflection transforms (#33)

Placement supports two local-axis reflection flags (serde default false), keeping
positive uniform scale and width. Its mapping is
`world = position + R(rotation) * scale * D(reflected) * (local - origin)`.
An odd reflection in the next placement reverses the previous rotation's sign;
axis flags compose with XOR. Inverse applies inverse rotation, then reflection
and reciprocal scale. Re-anchoring composition at a raw point retains far-origin
precision. These operations feed the existing path, bounds, anchor, hit-testing,
clipboard and partial-erasure pipeline; original stroke geometry/style is immutable.

Flip commands reflect in document coordinates around the complete selection's
bounds center, transforming all selected objects in one existing journal entry.
Page validation remains atomic and checks centerlines on their source page;
clipped stroke edges remain clipped. A flip that would move a centerline outside
the page is rejected without history mutation, with a visible explanation.
Only affected placements/caches change; the shared spatial index rebuilds lazily
on its revision key, as for movement/rotation. No new rendering engine is needed.

Text boxes now reflect their box centers while preserving readable glyphs, as
documented in the editable-text section below. Future groups must transform descendants exactly once;
connectors keep stable target IDs/local anchors resolved through reflected
Placement, with relation-aware routing/free-endpoint updates in the same command.
These are extension policies, not implemented content types. M2 must serialize
reflection and matching conventional PDF transforms; blank schema 1 is unchanged.


## M1.5 — Basic semantic shapes (creation slice of #24)

The repository has no separate “Basic Shape Creation” issue. #24 combines shapes,
styling and embedded text; this slice implements creation/manipulation only and
does not close that broader issue. No shape formatting/text UI or persistence.

Promote the existing tagged ObjectSnapshot to the canonical ordered store:
`Vec<ObjectSnapshot>` holds Stroke(Arc<Stroke>) and Shape(Arc<Shape>). Replace/Erase
journal entries retain affected mixed snapshots at canonical indices. There is
one identity/order/history authority. Read-only ink and live-ID views are derived
references/indexes, refreshed at commit/undo/redo; appends update incrementally.
Ink smoothing/pressure/mesh/eraser algorithms are unchanged. Shared selection uses
the same spatial-index implementation with exact per-variant narrow phases.

Shape is semantic vector geometry with stable identity, document/surface,
Placement, ShapeGeometry and ShapeStyle. Boxes retain positive local dimensions,
kind and corner radius; segments retain directed editable endpoints and optional
arrowhead dimensions. Position/rotation/reflection use Placement. Border color,
positive width/pattern and independent optional fill/color/opacity prepare future
styling controls. Z-order is the canonical vector position, not duplicated data.

Rectangle, rounded rectangle, circle, ellipse, triangle, diamond, straight line
and freestanding arrow use shared Canvas drag previews and commands. Boxes
normalize all drag quadrants. Shift constrains proportions or 45° line angles;
clicks/zero geometry create nothing. Release inserts/selects one object; Escape,
focus/tool/view changes cancel. Singleton box handles edit intrinsic dimensions
in local space (Circle/Shift preserve proportions); segment endpoint handles use
placement inverse and keep the opposite endpoint fixed. Group/ink transforms
reuse M1.4 proportional placement, rotation and reflection commands atomically.

Rendering caches convex fills/border paths as meshes by content/view/DPI/preview.
Rendering contours use stable 0.01-world-point chord tolerance, capped at 2048 vertices
per ellipse and 512 samples per rounded corner. Geometry selection uses tighter
0.025-point contours; curve bounds are analytic and polygon/head bounds use their
actual transformed vertices. Bounds only prune the exact narrow phase. Filled interiors
participate in point/crossing tests; line/arrow shafts and heads remain precise
vector hits. Lasso requires full contour envelopes and excludes lasso boundaries
intruding into filled interiors. Dash/gap/dot dimensions are captured independently in logical document points.
Ink erasers intentionally ignore semantic shapes; selection deletes/cuts them.

Future styling edits can replace Shape snapshots in the same journal. Future
connectors must add stable endpoint relationships and a perimeter-anchor/routing
adapter; current lines/arrows contain no attachment IDs or routing state. Groups,
text, resources and PDF graphics/embedded-data round trips remain separate work.
The defaulted positive-scale reflection contract remains; editable text uses the
readable-glyph reflection policy documented below.


### Persistent drag ownership and visual clipping

Selection transforms own frozen IDs, immutable Arc source snapshots, starting
pointer/surface/bounds, view transform and revision. They calculate one Placement
from the original pointer and use it for every member, regardless of visibility.
Rendering and release use captured membership. Changes to view/content cancel
rather than rebase a gesture. Release performs one source-validated journal
transaction; preview frames do not rewrite document geometry.

Viewport clipping belongs to the renderer, not the drag session. A translated
preview's clip is the inverse viewport in layer coordinates, replacing rather
than intersecting the screen-space clip. Hover loss preserves held gestures;
explicit release, contact cancellation and focus/button-state loss govern their
lifecycle. eframe's existing document-wide web mouse handlers remain authoritative;
the browser boundary adds only the missing explicit mouse cancellation event.


## M1.5 — Shape formatting slice of #24

Semantic ShapeStyle now exposes independent fill/border alpha, optional fill,
explicit border enablement, line pattern/width and start-arrowhead styling.
Existing Segment head and Box radius geometry remain authoritative. Directed
head contours feed bounds, selection and cached rendering after every Placement
or endpoint edit. No separate formatting object system or egui semantic types.

StylePatch and Drawing::format_shapes reuse the canonical snapshot Replace
journal for atomic compatible batch edits. UI-only widget/revision tracking
coalesces continuous adjustments when previous snapshots match exactly; history
retains original mixed values. Selection bounds/indexes refresh via revisions.
The frozen movement session and graphics-layer preview/clipping are unchanged.

ShapeDefaults is independent application state under DrawingPreferences, captured
on shape pointer-down and copied into newly created objects. Settings, contextual
selection and Format menus share patch widgets; selecting an object never mutates
defaults. New fields default for older schema-5 preferences/semantic styles.
Unknown fields still fail validation. PDF schema 1, storage and save guards remain
unchanged. #24 remains open for embedded/shared text; #25 still needs attachment
relationships, perimeter anchors, routing and relation-aware commands.


### Shared stroke patterns and joined borders

`stroke_pattern.rs` is UI-independent: PatternSettings stores independent logical
point dash/gap/spacing/diameter, and MeasuredPath removes duplicate vertices and
builds cumulative f64 arclength. It emits joined dash polylines and evenly spaced
dot centers for open/closed contours. Closed patterns fit whole periods with a
balanced gap seam; dot overlap prevention reduces count globally. Density caps
bound extreme inputs. These are derived geometry, not canonical saved objects.

`shape_border.rs` adapts those paths to anti-aliased egui meshes using explicit
closed tessellation and miter/bevel normals with a two-half-width miter limit.
All shape outlines and segment shafts share this adapter; heads use its solid
closed-path branch. Shape meshes remain content/view/DPI cached, and the existing
frozen drag/layer clipping pipeline is unchanged. Style bounds/hits include an
independently configured dot diameter. Future connectors can reuse open routed
polylines and these same style settings without restarting patterns at bends;
attachment identities, anchors and routing remain future work.

ShapeStyle's defaulted PatternSettings round-trips through semantic clipboard
snapshots/default preferences. M2 must encode the same effective dash array/phase,
round dots, joined outlines and transparency in conventional PDF graphics and
embedded edit data. No PDF codec/schema, sidecar or save lifecycle changes here.


## M1.6 — Straight magnetic connectors (#25 slice)

Add a distinct Connector tagged snapshot to the existing canonical store/protocol.
Semantic endpoints are Free surface-coordinate f64 points or Attached target IDs
plus stable cardinal Port identities and bounded last-position fallbacks. Anchors
are evaluated against local Shape geometry then Placement, including rotation,
reflection, proportional group scaling and intrinsic singleton box resizing.
Closed shapes only; no ink/line/arrow/connector targets, self-links or cross-surface/
owner links. Duplicate connections are allowed. Route::Straight is the only known
route; unsupported future variants fail explicitly.

Target IDs/ports are authoritative. Drawing keeps transient ID lookup/reverse
incident-edge indexes and refreshes linked fallbacks in the same validated Replace
transaction as target changes. Metadata index maintenance runs once per commit;
only incident connector geometry is resolved, never every route per pointer frame.
During gestures, Canvas evaluates endpoints against the current immutable-source
shape preview and frozen common transform. Cache keys invalidate only changed
geometry. No mutation of committed targets or endpoint links during previews.

Connector world endpoints use an identity CanvasObject placement adapter. Selected
free ends transform directly; attachments to selected targets follow those targets
once. Moving a connector without its target detaches that end. Deleting targets
detaches surviving incident ends at last positions in one journal command; undo
restores references, identities and order. HistoryEntry adds only transient primary
selection intent to the existing command, excluding incident updates from selection.
Clipboard remaps copied internal target IDs before insertion; uncopied targets
become free. Batch validation rejects malformed/missing/cross-surface references.

Rendering adapts resolved connectors to the existing segment/head and shared
stroke-pattern renderer. Styling reuses ShapeStyle and StylePatch; formatting
adapters preserve heads even when coincident endpoints suppress visible geometry.
No separate storage, formatting journal, note format, PDF codec/schema or saving
lifecycle. M2 must version/store authoritative references, ports, free points,
route/style and visible graphics together inside the same PDF.

Issue #25 includes orthogonal routing. This user-authorized slice is straight-only,
so #25 remains open. Future routes consume resolved endpoints, shape ports and the
shared measured-polyline renderer; routing/control data, collision policy and
labels require later explicitly implemented variants.

## Advanced local connector routing (#25)

The prior straight-only boundary above is superseded: Route now supports Straight,
Orthogonal { rail } and Curved { controls }. Canonical manual rail/control offsets
use logical document coordinates and are independent of egui and viewport zoom.
Curve control offsets follow their respective endpoints; rail offsets follow the
endpoints' midpoint. Shape movement does not reset manual routing. Connectors
remain the same stable-ID variant in Drawing and the existing command journal.

Attached endpoints add automatic/fixed preference and derived outward normal/AABB
fallbacks. Every authoritative resolution refreshes these from target transforms.
Automatic selection uses outward alignment and distance with a 20–40 logical-point
Schmitt dead band. A transient Drawing routing-hint map retains automatic choices
between immutable-source preview frames and release; no canonical edits occur
until the target transaction commits. Commit, cancellation, undo and redo clear
that cache. Fixed local ports never switch automatically.

Only the two endpoint obstacles influence orthogonal routing. Bounded candidates
include direct facing alignment, L/Z corridors and exterior detours. Scoring
penalizes crossings, reversals, length and bends; ties retain deterministic
candidate order. Overlapping targets may make clearance impossible, so the router
returns a deterministic least-penalty path. Manual rails intentionally permit user
paths through objects. No global obstacle graph or asynchronous routing exists.

Cubic geometry remains semantic; adaptive vector subdivision is derived only.
The derived Path shape adapter shares bounds/hits/region selection and the existing
joined-stroke renderer. Endpoint arrowheads use exact cubic derivative directions;
patterns measure the whole polyline once. Route caches avoid reflattening unchanged
connectors. The reverse relationship index still limits authoritative updates to
incident connectors; group transforms are applied once.

Mode, automatic-anchor and reset changes batch into one Replace command. Manual
handle editing uses the existing frozen view/revision gesture owner, one release
commit, Escape/focus cancellation and viewport-independent pointer tracking.
Future obstacle avoidance can extend the routing boundary without changing target
references, clipboard remapping or history. No text labels (excluded by #25),
PDF persistence, sidecars or unrelated canvas architecture changes.

## Editable rich text (#26, M1.7)

TextObject is the fourth canonical CanvasObject variant. Stable IDs, surface,
Placement, ordered snapshots, selection, clipboard and Replace/Erase history use
the same store as ink, shapes and connectors. TextContent/TextStyle are portable
serde types independent of widgets, filesystem, font handles and their host.
TextContent stores UTF-8 source, a fallback/typing-default style, sorted formatting
runs with Unicode scalar ranges, and paragraph styles. Each run independently
captures family, size, bold, italic, underline and RGBA. Adjacent equal runs merge;
range operations expand to extended grapheme boundaries. Insert/delete/replace
update runs and paragraph membership together. Full rich replacements adopt the
clipboard’s first paragraph style; partial insertions retain the destination
paragraph. Inserting a combining character
inherits its resulting grapheme's first character style. Limits remain 64 KiB.

The reusable text_layout editor supplies a custom egui TextBuffer. Its semantic
operations update runs before egui requests mixed-style layout, including during
IME composition; editing never switches to a plain-text presentation. egui retains
caret/navigation/selection/IME responsibilities. Preedit stays transient. Canonical
edits and formatting use the shared rich object journal with bounded typing
coalescing; the framework's string-only undo history is cleared. Active keyboard
and menu undo/redo restore full content/paragraph/layout snapshots.

The TextSession CCursorRange is the sole editing selection owner, retaining both
endpoints, direction and row affinity. Widget state is synchronized before editing;
unfocused egui cursor collapse is discarded by rehydrating that cache afterward.
Popup/browser interaction disables editor input and paints the retained range with
the same mixed-style galley as an inactive selection. Focus returns after controls
close; only actual editor input updates the session selection. FontBrowser freezes
sources but derives its range from that same suspended session, without a second
selection snapshot. Preview keys cannot reach TextEdit.

Character controls operate on the retained selection, snapping outward to grapheme
boundaries; an empty selection updates transient typing style only. Property
patches leave all unrelated run attributes intact. Controls expose mixed family,
size, bold, italic, underline and color. Paragraph controls target paragraphs
intersecting the selection (or caret paragraph); newline insertion inherits the
paragraph's alignment/line spacing/spacing. Standalone text has only TextLayout
resize metadata and invisible width/height bounds. Decorative background/border/
padding/radius/opacity data is no longer modeled or rendered; its legacy reader
retains text/IDs/geometry/resize and consumes known old styling fields. The writer
emits only layout.resize. Future Shape + Text owns shape styling separately.

Bundled DejaVu Sans/Mono (four faces), Droid CJK and egui fallback fonts remain.
Native text_fonts uses fontdb's platform font discovery (Linux fontconfig and
system/user directories, Windows/macOS supported discovery directories). Catalog
names are deduplicated. Font providers query family/weight/slant on demand, cache
shared face bytes/index, and retain bundled fallback chains. Display and normalized
metrics use the same providers; arrow previews never reset the font atlas.
WASM intentionally lists bundled families. Local Font Access/queryLocalFonts is
experimental, permission/policy/secure-context dependent, and unavailable in many
browsers; no local-font enumeration bridge is implemented or implied. A missing
native family falls back while retaining its semantic name. Font embedding and
embedding-license handling remain required before M2 PDF export.

A font-browser session freezes source objects and the selection. Navigation builds
transient previews, never canonical replacements. Escape/Cancel discard previews;
Enter/mouse selection writes at most one rich journal operation. Arrow keys belong
to the browser. Filtering, virtual scrolling and visible-row font-name previews
avoid loading the entire catalog into the atlas. XiToc-to-XiToc text copy/paste
retains runs/paragraphs in a session clipboard alongside normal plain text; external
clipboard formats currently enter as plain text. Whole-object clipboard retains
all semantic content. No HTML/RTF clipboard interoperability is claimed.

Unhinted unit-DPI metrics establish canonical paragraph wraps and row positions;
actual-size font raster rows map to those glyph/caret positions at 50–400% and
across DPI changes. Paragraph alignment and spacing share those metrics. Justify
expands only breakable word-gap advances on non-final wrapped rows and shifts
following glyphs, preserving all letter advances. It skips single-word rows and
paragraph endings; explicit newlines terminate paragraphs. Unspaced scripts retain
natural spacing. Full bidirectional/RTL layout remains an egui engine limitation.
The screen raster/decoration mapping, caret and hit-testing all
consume this geometry. This deliberately avoids egui's default justification,
which can also distribute space between letters. Width changes reflow and justify
again. Paragraph patches never alter inline formatting. All eight
local handles use frozen source, original pointer displacement, view/revision,
viewport-independent ownership and one release transaction. Reflow changes wrap
width/container height without changing type size; content establishes minimum
height/width instead of losing text. Scale corners project onto the original
diagonal, preserve aspect ratio and uniformly scale mixed sizes within supported
limits. Edges always reflow. Opposite anchors are restored after layout fitting.
Settings → Text initializes future boxes; each existing box owns its own mode.
Group transforms still share immutable content and use uniform Placement scale.

Rotated boxes render rotated and resize in their local coordinates; editing uses
the existing explicitly labeled unrotated overlay. Reflections relocate the
center while retaining readable glyphs. Page fitting preserves source even when
the page clips the footprint; editing scrolls long content. Geometry beyond page
limits remains subject to the existing page constraints.

The same TextContent, ranges, paragraphs, font service and layout/editor APIs now
host ShapeText and sticky notes (M1.9/M1.10). Connector/formula labels remain
future hosts. There is no PDF/schema/save change: editing remains memory-only,
dirty export stays blocked, and future PDFs must embed matching font assets,
visible graphics and XiToc/document.json in one file. The paragraphs below record
the later M1.10 sticky-note model and its explicit grouping/persistence limits.

## M1.10 sticky notes

A sticky note is a Shape with rounded-rectangle geometry, normal ShapeStyle fill,
shared ShapeText rich content, and optional `StickyNoteOptions` for shadow and
automatic height. This reuses one canonical object for stable identity,
placement, selection, transforms, clipboard, undo/redo, and magnetic connector
anchors. Text input uses the existing Shape-target TextSession adapter.

The top toolbar creates a default-size note at the pointer and starts that shared
editor. Its Note appearance controls patch background/shadow/auto-height while
Text | Paragraph remain independent; the per-device default color only affects
future notes. Manual resizing through any of eight local grips disables
auto-height for that note. The shape edit journal updates dependent connector
routes in the same transaction. If Page bounds prevent growth, content remains
unchanged and the overflow marker indicates the note needs more room. This model
was group-compatible through the shared object protocol; M1.11 below implements
grouping. No PDF payload or persistence change is part of M1.10.

## M1.11 — Group ownership, locks and stacking contexts

`ObjectSnapshot::Group(Arc<Group>)` participates in the shared CanvasObject store.
A Group owns an ordered list of immediate child IDs, a stable ID, document/surface
ownership and a lock flag. Children retain their IDs and editable world-space
placements. No separate local group transform exists: a parent operation expands
the forest once and applies the common delta to every descendant once. Cached
union bounds are derived at commit and omitted from serde. The shared clipboard
validator rejects missing children, cycles, repeated ownership, incompatible
surfaces/documents and hierarchies deeper than 64 parent links.

Group children define their stacking context; root order comes from the canonical
object sequence. At transaction boundaries the same sequence is normalized into
postorder blocks (children followed by their invisible container). Rendering walks
that sequence; point picking chooses the highest matching leaf index and promotes
to the immediate object in the current editing scope. This supersedes the older
shape-over-wire priority. A group is inserted at the highest selected sibling's
position; internal order is preserved, with nonselected siblings retaining their
relative order. Arrange changes only the active sibling context, preserving the
relative order of a multiple selection. Ungroup replaces just the container with
its immediate children, preserving nested groups and effective visible order.

`Drawing.parents` is a derived ownership index refreshed at commits/history;
`editing_group` is transient. Double-click enters one group level, after which a
second double-click edits a child text host or enters a nested group. Escape first
leaves text editing, then exits one group level. The canvas labels group editing.
Ordinary click/area/select-all operate on immediate unlocked siblings. Containment
and lasso require all descendant leaves to match; crossing requires any leaf.
Empty space inside a group's bounds is not a geometric hit. New objects/pasted
roots join the active group through the same transaction.

Every content variant has a default-false canonical `locked` flag. Effective locks
include ancestors. Locked objects are omitted from ordinary selection, and domain
mutators also reject protected changes. A parent cannot transform/delete a locked
child indirectly; unlock that child first. Ungroup can release locked children
without changing their lock flags or geometry. Right-click geometry explicitly
targets the outermost locked ancestor for Unlock; repeated unlocks retain nested
locks. Ink erasers edit only unlocked ink in the active context. Pen creation is
independent of existing locked graphics. Duplication preserves individual locks.
Locks are in-memory semantic state pending M2, not persisted PDF data.

Transforms retain the persistent frozen drag session and cached layer previews;
selection caches expanded descendant IDs until membership/revision changes.
Uniform group scaling changes Placement, preserving raw ink and mixed text runs;
readable text reflection follows the existing host policies. Attached connector
ends resolve from transformed shape geometry using stable target IDs, including
external incident connectors, in the existing reverse-index transaction. Internal
attachments are remapped on copying; uncopied targets become free at resolved
positions, following the existing safe clipboard policy. Orthogonal routes retain
their documented document-axis policy.

Organization normalizes once at command boundaries, never during drag samples.
It compares Arc-backed before/after sequences and records only changed slots in
the existing Replace journal. Undo/redo restores hierarchy, order, locks and linked
fallbacks together; grouping/ungrouping retain distinct undo/redo selection intent.
There is no second history, geometry store, PDF codec or save lifecycle. This
provides ownership/scope and bounds seams for later Alignment & Smart Snapping;
those tools still need their own candidate/gesture rules and performance tests.

Attachment-derived geometry still follows an unlocked external target when a
connector is locked; locking a connector does not lock its targets. Target deletion
still safely detaches surviving references in the same undo transaction. Locks
protect direct edits, not stale/dangling derived connector caches.

## M1.12 — Alignment, snapping and distribution

`snapping.rs` is a platform-neutral geometry engine. `SnapSettings` carries device
preferences/session options; `SnapSession` contains captured target bounds, sorted
per-axis edge/center features, neighbor orderings, per-axis target latches and up
to two temporary guide records. `canvas_snapping.rs` adapts this to the existing
Canvas controller. Movement continues to use the frozen DragSession, original
pointer/view/revision and immutable source snapshots. A snap is a correction to
that sample's proposed delta, never an accumulated mutation or a new drag origin.

Candidates are immediate siblings on the same surface and current group editing
scope. Selected descendants are excluded; locked siblings remain references.
Shape/text/note/ink bounds are document-space AABBs including visible envelopes;
groups union compatible descendant bounds. Connector paths are excluded, including
inside groups, because externally anchored wires are not rigid rectangular
content. Groups containing only connectors are not rectangular snap/alignment
objects. Candidate geometry is captured once per gesture. Sorted feature ranges
avoid full geometry or hit-testing work on each sample; equal-spacing searches
inspect at most 32 nearby candidates on each side. No viewport membership limits
ownership or freezes/restarts an offscreen drag.

Edges match edges (left/right and top/bottom, including opposite edges); centers
match centers. Each axis solves independently. Sensitivity Low/Normal/High is
4/8/12 logical screen points, divided by the view scale. The first closest match
wins with deterministic feature/ID ties. Its latch stays until displacement exceeds
1.5 times that threshold; an unsnapped proposal always comes from the original
source/pointer. Hold Alt after starting a drag to bypass and clear latches;
release Alt to resume. Alt-click keeps its existing selection-subtraction meaning.
There is no animation, low-pass filter or pointer lag.

For common horizontal/vertical rows, the nearest compatible neighbors straddling
the moving box can suggest equal gaps. Perpendicular bounds must overlap, neighbors
must leave enough room for the moving box, and negative/overlapping final gaps
are rejected. Centering the box in that available interval handles unequal sizes.
Spacing and edge matches compete by correction distance, with existing latches
retained. Thin, screen-sized accent guides and gap brackets/numeric distances are
paint-only overlays; they never enter selection, clipboard, history or PDF data.
Rejected page/minimum-size corrections clear their feedback.

Resizing uses existing opposite-anchor handles and immutable-source resize APIs.
Axis-aligned shapes/notes/text snap changing world AABB edges. Rotated hosts snap
the active world-space grip to reference AABB edges; local edge grips stay on their
one-dimensional rail. Proportional group/ink/text scaling chooses one achievable
edge and derives one scalar around the frozen opposite anchor. A projected snap
must also fit the screen-space movement tolerance, preventing nearly parallel
rails from amplifying a small correction into a large jump. Text measurement and
page/minimum-size limits remain authoritative; mixed formatting runs keep their
existing Reflow/Scale policy. Guides are reconciled against the actual result.

`alignment_commands.rs`, a private Drawing child module, implements six explicit
canvas alignments plus two equal-gap distributions. Only unlocked immediate
siblings with fully unlocked descendants can move. Collective eligible bounds
provide alignment references; locked selected IDs are excluded without unlocking.
Distribution sorts by start coordinate, pins the first/last objects, and subtracts
all interior widths/heights before dividing the remaining span into equal gaps.
Insufficient room produces an error without mutation or history. Objects retain
size, rotation, styles, IDs, rich content, ownership and stacking order.

Different per-root translations expand descendants once into the existing Replace
transaction. Reverse connector dependencies resolve only affected attached ends
in that same command. A container-owned connector retains external attachments;
direct wire drags retain their existing detach policy and clipboard copies still
remap internal references/detach external ones. Manual route policies are unchanged.
One command or released gesture is one undo entry; cancellation and guides are not.

Preference schema 7 migrates schemas 1–6 with independent snapping defaults.
Settings → Snapping sets defaults for future editors; the TOP Snap menu changes
only the active editor. Object snapping, guide visibility, grid snapping and grid
visibility are independent. Grid spacing is 1–4096 document points (default 32),
with origin zero on each Page/Whiteboard surface. Both layouts share the existing
dot-grid style; display density may thin at low zoom while snapping still uses the
configured spacing. Grid visibility does not control snapping. PDF schema/storage
and memory-only save/discard safeguards remain unchanged.

Page movement clamps the free proposal before adding snap corrections and
reconciles feedback per axis against the final legal result. A rejected correction
on one axis does not discard a valid independent correction on the other.

## M1.13 — standalone editable formula objects

`FormulaObject` is a regular shared `CanvasObject` with stable UUID, document and
surface owner, `Placement`, original UTF-8 LaTeX, RGBA color, and derived local
width/height/baseline. Source is canonical; layout metadata and render shapes are
rebuildable. Bounds participate in existing picking, area selection, transform,
group, lock, stacking, alignment, and clipboard flows. Uniform scale preserves the
math layout proportions; reflections relocate the formula while keeping glyphs
readable. Rotation and group transforms continue through Placement.

The top-toolbar ∑ tool starts a source session at the clicked document point.
Double-click on a selected formula opens the same editor. The multiline source field
previews on change; Finish commits, while Escape/Cancel discards the draft. A source
edit is one replace-history operation, and repeated contextual color samples merge
into one history entry. Object copy/paste stores source and formatting in the bounded
clipboard envelope and gives the pasted object a new ID.

`formula_render.rs` uses LaTeX-Rust's math parser and layout with bundled STIX Two Math,
then translates its vector shapes into XiToc's egui painter. A session-local cache is
keyed by object ID/source/color; only changed formulas re-render. Limits are 16 KiB,
128 tokens and parser depth 32. This renderer is bounded and synchronous; it does
not create background worker jobs. Invalid input remains available in the editor,
shows an error/invalid marker, and retains the last valid preview. No source is
executed and no external files/services are accessed. Supported syntax follows the
library's math-mode subset (fractions, roots, scripts, symbols, large operators,
matrices/cases and aligned math); full LaTeX documents/packages, text mode and TikZ
are outside scope.

The dependency's optional egui adapter targets 0.36 while XiToc pins 0.37, so the
adapter converts vector primitives at the UI boundary; this also means two egui
versions are linked. The crate currently requires Rust 1.99. Fonts are bundled and
initialized once. There is no formula PDF serialization in M1; M2 must store source,
color, placement and matching visible vector output inside the same PDF payload/page.

## M1.13 typography and LaTeX configuration enhancement

`latex_config.rs` adds portable serde settings, bounded custom-command expansion
and effective math-fragment assembly. Global settings use existing Preferences;
DocumentData owns document additions. Drawing holds current document settings and
an effective global snapshot alongside objects; a Latex journal command restores
both configuration and measured formula bounds atomically, including group bounds.
Applied global changes preflight all open documents; each document can undo its
own change without mutating application preferences or other tabs.

`formula_render.rs` retains LaTeX-Rust OpenType MATH layout with the bundled Latin Modern Math face but uses original
SVG paths and resvg antialiasing instead of upstream egui meshes. Layout is cached
by source/color/effective settings; physical-resolution textures are separately
bucketed by DPI × zoom × object scale × quality. Movement only changes quad
coordinates. `ui/latex_controls.rs` shares validated draft editors. No PDF formula
persistence is added; the blank encoder rejects nondefault document LaTeX settings.
See LATEX_CONFIGURATION.md and FORMULA_RENDERER_EVALUATION.md for syntax, limits,
font licenses, alternatives and resolution/memory tradeoffs.

## M1.14 editable raster images (#49)

`image_object.rs` adds ImageObject to the shared CanvasObject/ObjectSnapshot store.
Placement carries uniform scale, rotation and true local-axis reflections; positive
local dimensions allow free width and height resizing.
The canonical sequence, group forest, locks, selection, snapping, alignment and
Replace journal remain authoritative. Eight local resize handles capture immutable
sources and the shared DragSession view/revision guard. Resize resolves pointer
displacement and live Shift state against that immutable source. Proportional
corners project onto the original diagonal. Proportional edges scale about the
opposite midpoint. Shift preserves the captured displayed ratio, including
previous stretching. The effective snapshot feeds both rendering and selection.
Movement uses the existing selection transform session. Asset bytes stay shared.

ImageAsset is an immutable resource with a SHA-256 content ID, original compressed
bytes in Arc<[u8]>, and orientation-correct pixel dimensions. Objects own shared
Arc handles to these resources, rather than filesystem paths. Drawing interns
assets by content ID using a weak registry; object/history/clipboard snapshots own
resource lifetime. The registry bounds retained assets (including undo/redo) to 16
unique assets / 128 MiB per document. Deletion retains resources needed by undo.
Cross-document copies carry resources; repeated copies share bytes in memory.
Clipboard version 2 writes one asset table and image references; older object-only
version 1 interchange remains supported. This is transient interchange, not a new
native note format. System clipboard payloads are bounded at 64 MiB; larger image
copies use an explicit XiToc session clipboard fallback, including Cut safety.

`image_import.rs` handles explicit picker/drop reads and screenshot encoding.
Native reads/decoding run on a worker; imports capture a document-owned channel and
surface/position so completion cannot target a different tab. Web uses permissioned
file handles and clipboard-event files without fetching URLs. An image paste bridge
leaves text/formula editing alone; drop coordinates are forwarded from DOM events
because eframe's file-drop event omits them. Web decoding is synchronous and bounded;
large first imports can pause the browser. Nothing is inserted before decode succeeds.

The decoder accepts PNG, JPEG and WebP only, applies available EXIF orientation,
limits compressed input to 16 MiB, dimensions to 16384 per axis and 32 megapixels,
and constrains decoder allocation. SVG and external resources are not supported.
Display RGBA is derived once, downsampled to at most 2048 per side (or the GPU limit),
then cached per asset as a linearly filtered texture. Zoom, placement, opacity,
selection and dragging do not decode or upload unchanged textures. Nonvisible
images skip painting. Texture caches release deleted/replaced assets; undo may
rebuild a released texture from retained originals. At most 16 unique display
textures per document bound this cache to approximately 256 MiB before overhead.

Assets and image objects are memory-only until M2. No sidecars or PDF payload/codec
changes are introduced. Existing dirty/export/discard protections apply to images.

## M1.14 embedded file attachments (#53)

Before attachments, Drawing's weak registry interned original image bytes via
ImageAsset. Object, undo/redo and clipboard snapshots owned the strong Arcs.
The portable CanvasObject protocol supplied placement, bounds and identity.
Native and browser import ran through separate adapters.

Attachment extends the same snapshot protocol. It stores identity, page
ownership, local card dimensions, placement, source filename and editable
display name. BinaryAsset now owns the original bytes for both attachments
and visible images. SHA-256 identifies identical bytes even when their names
differ. ImageAsset wraps the shared content with decoded dimensions. Drawing
interns the binary Arcs across both kinds and enforces 16 assets and 128 MiB
of retained original content per document, including history. Each file is
limited to 16 MiB. History and session clipboard snapshots keep resources
alive while referenced.

Clipboard v3 writes one binary table for selections containing attachments.
Image and attachment snapshots reference the same table by hash. Decode
verifies hashes, limits, identities and relationships before insertion.
Image-only v2 and object-only v1 still work. Large copies use XiToc's session
clipboard. Pasting remaps object and document IDs and interns assets into the
destination. Original bytes remain shared across transforms and copies.

Attachment cards use the oriented editing frame, shared movement, rotation,
alignment, grouping and journal. Intrinsic corner and side resize changes
the card dimensions and preserves the anchor. Native picker, export and
opening run off the UI thread. Browser File reads use bounded async input.


## M1.15 — Editing existing ink (#55)

Stroke RGB, alpha, base width, pen type and pressure response settings are
captured object attributes. Style edits share immutable raw sample arrays with
their history snapshots and retain smoothing metadata, transforms and IDs.
Width multiplies the same stored pressure response and the current placement
scale. Disabling pressure uses a factor of one. Samples without pressure
measurements use the same factor regardless of the toggle. Nib geometry is
selected by pen type independently of alpha. Highlighter uses a flat nib.
Monoline and Pressure Pen share a round nib and can both render retained
pressure when enabled.

The journal handles compatible strokes as one transaction, including selected
groups' unlocked descendants and any updated derived group bounds. A pointer
gesture coalesces to one transaction and keeps the selected root IDs for Undo
and Redo. Centerline and interpolated pressure caches survive appearance edits.
Geometry-affecting styles update the mesh key. RGB and alpha within a coverage
mode tint the existing mesh coverage. Crossing between opaque rounded chunks
and translucent coverage requires a mesh rebuild.

M2 must serialize authored RGBA, base width, nib style, pressure settings and
samples, smoothing, object order and transforms. Visible PDF graphics must fill
a unioned variable-width outline once or use an equivalent isolated per-stroke
transparency group so self-crossings match the editor. Separate PDF strokes must
composite in document order. Current PDF persistence remains unchanged.


### Phase 2 ink rendering (#57)

The stroke controller consumes ordered samples in the canvas pass. Adaptive
smoothing updates a bounded trailing part of the path and emits the latest
confirmed position immediately. The displayed path and interpolated pressure
flow into the same cache when the gesture enters history.

Wide opaque strokes use tangent quads around the pressure-dependent disks.
Only exposed arcs are tessellated. The arc subdivision depends on radius
and angle, with a 0.15 physical-pixel sagitta target. The previous sweep
simplification and chunk culling still apply. Thin strokes keep the atlas
path. Very steep radius changes use the containing endpoint disk.

Translucent strokes maintain stable and provisional coverage in screen tiles.
A change updates the tiles touched by the previous and revised tail and
promotes stable batches to each tile's union. Full interior and antialiased
fringe are triangulated together with a padded working area. Tile meshes are clipped to disjoint physical-pixel-aligned regions while
retaining interpolated fringe coverage. This lets tiles share the canvas
scissor and each pixel receives one contribution from the stroke.
Separate strokes use source-over in document order. The viewport limits
retained screen tiles per stroke. Working unions are released on completion.
Pan, zoom, DPI, viewport or geometry style invalidate the derived view.
The original whole-stroke union is also used by manipulation and erase
previews where normal viewport tiles would be clipped in the wrong space.

Both targets still use egui and Glow. egui assembles visible meshes each
frame and Glow streams the resulting vertex/index data. The change reduces
opaque mesh payload and translucent rebuild work using the existing renderer.
It adds no stroke textures, shaders or native/WASM-specific GPU resources.
The canonical editable path and independent PDF storage rules are unaffected.

## Scientific Code Listings (#64)

Listings share Attachment geometry and the original-byte BinaryAsset.
Authored state includes source path, preset snapshot, configuration text,
line-range expression, title policy and preferred width. The app's existing
LaTeX preferences persist named style snapshots and the import default.
Listing directives stay separate from mathematical configuration.

Canvas caches decoded text, offline highlighting, measured dimensions and
text galleys. Layout uses all selected original lines and computes its frame
from wrapped rows and title. Rendering culls source rows against the canvas
viewport. Page overflow reserves editor margin without changing paper
geometry. The same oriented frame and journal carry placement and geometry.

Native polling does metadata checks and reads changed paths on a worker.
Only paths explicitly chosen in this process are approved. Clipboard links
are hints unless that path is already approved. Automatic synchronization
updates the live object and derived bounds outside journal entries. Undo
restores authored state, then the watcher reconciles the restored active
link. Invalid or missing files retain the last valid snapshot. Web uses
snapshots and explicit reselection. See [Code Listings](CODE_LISTINGS.md).

## Scientific coordinate systems (#63)

`Coordinate` is a canonical CanvasObject snapshot with a stable ID, explicit
surface ownership, placement, frame size, lock state and shared immutable
configuration. Separate 1D markers, 2D curves and 3D surfaces preserve their
authored data across preset changes. The unified dialog owns a draft. Apply
replaces one snapshot through the ordinary journal and Cancel releases it.
Selection, clipboard and group transforms use the existing object pipeline.

The platform-neutral expression grammar evaluates bounded arithmetic without
I/O or TeX. Plot samples are stored in mathematical coordinates in a transient
cache keyed by expression, ranges, domains and sampling quality. Projection,
axes, grids, labels and line patterns are a second cache in local frame
coordinates. Color and viewpoint edits reuse unchanged samples. Canvas
translation and rotation compose with that frame and reuse the geometry.
Preview and canvas share the same vector renderer.

The authored coordinate snapshot also retains its last valid TikZ-subset source.
The modal keeps a private draft containing structured settings and editor text.
Parsing is bounded and allowlisted, with no TeX process or external resources.
Supported edits update the same `Config`; malformed source leaves the last valid
configuration available for preview and cannot be applied. Tab switches do not
regenerate source. A graphical edit regenerates managed statements while
retaining authored comments. The source parser and generator live in
`coordinate_tikz.rs`; the dialog and shared preview layout live in
`canvas_coordinates.rs`.

The 2D mapping centers ranges in the frame and uses equal distances per unit
unless explicitly disabled. The 3D orthographic basis projects the positive
octant and a bounded wireframe. Surface domain and axis clipping are in
mathematical coordinates before projection. See
[Scientific Coordinate Systems](SCIENTIFIC_COORDINATES.md).

## Rendering quality and physical pixels (#70)

Ink uses the same editable samples and quadratic reconstruction on the live
and committed paths. Flattening selects the number of chords from curvature,
with a 0.016 document-point midpoint error target and a subdivision cap.
This keeps the derived path stable across zoom changes and shared with
erasing. Thick ink tightens screen-space simplification. Translucent ink
still unions stroke coverage before opacity is applied. The renderer keeps
the existing local tile and stable-tail caches.

LaTeX and coordinate labels share Latin Modern Math outlines. Formula
textures use physical density from object scale, canvas zoom and DPI.
Half-octave buckets bound rerasterization. High-quality mode resolves 2×2
premultiplied coverage before upload when it fits the raster budget. The
side and total sample limits bound large-formula allocations. Offscreen
formulas skip layout and raster work in the canvas paint pass.

The plot sampler buckets projected extent in physical pixels. Within the
bounded recursion depth, it refines curves and wireframe runs according to
midpoint error and keeps the existing domain and discontinuity checks. A
sampling-only change retains cached math labels. Preview and canvas use
the same sampler. Both native Glow and browser WebGL use existing epaint
feathering for coordinate paths. No global multisampling change is needed.

## Continuous ink and Whiteboard panning (#72)

Both live and committed opaque ink consume the pressure-bearing path derived
from editable samples. The adaptive quadratic path and its existing physical
precision target remain shared by paint and erase. The previous thin-ink
renderer painted each segment and disk separately. The previous thick-ink
renderer carried tangents within a chunk and emitted caps at chunk ends.
Its use of egui's clockwise normal disagreed with the arc sweep convention.
The geometry diagnostic exposed caps drawn inward and open wedges at bends.
The renderer now derives the normal in the same angular convention as its
arcs.
The opaque renderer now uses tangent strips with an exposed round join at each
bend. At chunk boundaries the following chunk owns the join and inherits the
incoming tangent. The simplifier keeps the boundary tangents. A live chunk is
rebuilt if its endpoint becomes an internal seam. Centered feathering fades
coverage across one physical pixel and handles subpixel widths. Translucent ink
still uses per-stroke union coverage.

Whiteboard paint maps the viewport back into document space and queries the
existing revision-keyed bounds hierarchy before allocating object caches.
Candidates are painted in original stacking order. A screen margin accounts
for shadows and edge feathering. Provisional transforms retain the ordered
full traversal so moved objects and linked connectors can enter the viewport.
Page overflow keeps its existing rendering path.

Camera translation within the same scale and DPI reuses cached opaque ink
and shape meshes. The paint pass translates visible submissions, so epaint
still assembles the visible vertices each frame. Translucent tile caches retain
a small overscan margin and rebuild when the viewport leaves it. Scale, DPI
and semantic style differences still invalidate the relevant cache. Listing
dimension measurement is gated by document revision and DPI. The shared
native and browser renderer needs no new dependencies or GPU settings.

### Many completed highlighters

A tiled stroke's reusable region is based on the intersection of the viewport
and its projected pressure envelope, with room for the coverage fringe.
Moving the viewport beyond an old overscan margin does not rebuild the stroke
if the saved tiles contain all relevant coverage. This preserves live tile
meshes on release. Very long strokes continue to use viewport-sized tiles.

An eligible completed marker without retained live tiles uses one coverage mesh.
The complete path is limited to 256 derived points and a 1,536-point projected
extent on each axis. It reuses the same flat nib sections and physical
simplification tolerance as the tiled renderer, then unions the sections once.
Tile clipping discards unreferenced vertices before a mesh is cached. Each
marker remains an independent premultiplied-alpha submission in object order.

The Linux client-drawn root frame requests surface transparency and uses an
opaque rounded egui shell while restored. Its inset is reserved for
`BeginResize`. Maximized and fullscreen root viewports use square edges.
The canvas and document layers retain their existing rendering paths. Tab
reordering moves the open editor along with its document and remaps only the
active index. The secondary viewport host owns shared dialog visuals while the
original configuration components continue to own draft state and apply actions.
