# XiToc codebase guide

This implementation map began with an audit of main `8fc0f94` (2026-11-02,
including PR #29) and includes the subsequent Selection/Lasso Escape follow-up.
It describes implemented source, not the entire product roadmap.
See [architecture decisions](ARCHITECTURE_DECISIONS.md) for constraints and
[development log](DEVELOPMENT_LOG.md) for evidence of how the code evolved.
[ARCHITECTURE.md](ARCHITECTURE.md) retains milestone contracts;
[TEST_PLAN.md](TEST_PLAN.md) contains historical verification and manual procedures.

## Current capability boundary

XiToc edits vector handwriting in memory on Page Notes and Whiteboards. Pen
presets, smoothing, pressure where delivered, both erasers, selection/lasso,
move/proportional resize, clipboard operations and undo/redo are implemented.
Rotation has a live group handle and 15-degree Shift snapping; Group/Ungroup, Lock
and scoped Arrange commands are available in the Edit/context menus. Cut and arrow-key nudges are
implemented alongside the existing clipboard and manipulation commands.
Object edge/center/equal-spacing and grid snapping, visual guides, scoped canvas
alignment and equal-gap distribution now share those gestures and commands.
Stroke, Shape, Connector, Text and Group are implemented canvas-object content types. Shapes include
rectangle, rounded rectangle, circle, ellipse, triangle, diamond, line and arrow.
Sticky notes are Shape objects with note-specific appearance/auto-height options
and ShapeText content; they share selection, transforms, clipboard, history and
magnetic connector anchors with shapes.
Selected shapes support contextual fill/border/opacity/pattern/radius/arrowhead
formatting, mixed-selection batch changes and separate persistent creation defaults.

The PDF codec creates and reopens **blank** native documents. It does not save or
reload handwriting. Dirty drawing disables browser PDF export; Ctrl/Cmd+S explains
the M2 limitation. Ordinary PDFs open as read-only with no PDF preview renderer.
Images and formulas are editable in memory. Multipage creation,
browser directory handles, ink autosave and crash recovery remain planned.

## Crate and module map

The repository is one binary crate, `xitoc`, not a Cargo workspace or a library
with `src/lib.rs`. Semantic boundaries are Rust modules, not separate crates.
[Cargo.toml](../Cargo.toml) uses edition 2024, minimum Rust 1.95, exactly pinned
egui/eframe 0.37.0, and eframe's Glow rendering and persistence features.
`Cargo.lock` records transitive versions. No application backend is configured.

| Source | Responsibility and principal types/functions |
| --- | --- |
| [main.rs](../src/main.rs) | Module declarations, native `main`/`run_native`, WASM `WebRunner::start` |
| [app.rs](../src/app.rs) | `XiTocApp`, `Opened`, `Pending`; `show`, `act`, `open`, `refresh`, `creation_dialog`, preference persistence and discard guards |
| [document.rs](../src/document.rs) | `DocumentData`, `DocumentKind`, `Layout`, `PageGeometry`, `Viewport`, `Document`, `Location`, `pdf_filename` |
| [editor.rs](../src/editor.rs) | `Editor`; layout, page scrolling, Whiteboard navigation/grid, calls into `Canvas` |
| [drawing.rs](../src/drawing.rs) | `Stroke`, `InkPoint`, `Surface`, `PressureStyle`, `Smoothing`, `Transform`, `Drawing`, private `Command`; semantic mutations/history |
| [object.rs](../src/object.rs) | `CanvasObject`, `ObjectId`, `ObjectType`, `ObjectSnapshot`, `ObjectBounds`, `Placement`, `hit_stroke_path` |
| [canvas.rs](../src/canvas.rs) | `Canvas`, `Tool`, `Gesture`, `Erasing`, `Cached`, `PartialPreview`, `RotationPreview`; ordered input, previews, cached mesh rendering |
| [canvas_selection.rs](../src/canvas_selection.rs) | Private `canvas::selection_ui` submodule via `#[path]`; `SelectionGesture` and additional `impl Canvas` methods for selection/clipboard/previews |
| [selection.rs](../src/selection.rs) | UI-independent `Selection`, `SelectionCommand`, `Membership`, `LassoRegion`, `rectangle_matches`, `move_by`, `scale_about` |
| [connector.rs](../src/connector.rs) | Connector, Endpoint, Port and route semantics; border anchors, fallbacks, style and clipboard remapping |
| [canvas_connectors.rs](../src/canvas_connectors.rs) | Source-port and endpoint gestures, snap candidates/feedback and relationship-aware rendering previews |
| [shape.rs](../src/shape.rs) | UI-independent `Shape`, `ShapeGeometry`, `ShapeKind`, `ShapeStyle`, vector contours, hits/regions and local handle edits |
| [stroke_pattern.rs](../src/stroke_pattern.rs) | UI-independent PatternSettings and cumulative MeasuredPath; joined dash slices, closed fitting and evenly distributed dots |
| [shape_border.rs](../src/shape_border.rs) | Shared cached border adapter with closed miter/bevel tessellation for outlines, shafts and heads |
| [canvas_shapes.rs](../src/canvas_shapes.rs) | Shared-controller shape draft input, endpoint/corner adapters and view-keyed mesh caching |
| [object_clipboard.rs](../src/object_clipboard.rs) | `ObjectBundle`; capture, bounded validation/encode/decode, paste/duplicate with fresh IDs |
| [smoothing.rs](../src/smoothing.rs) | Incremental `Preview::update`, `path`; local adaptive quadratic geometry/pressure |
| [partial_erase.rs](../src/partial_erase.rs) | `Cuts`, `PartialCut`, `clip_segment`, `clip_tapered`, `path_pressures`, `fragments` |
| [eraser_index.rs](../src/eraser_index.rs) | `EraserIndex`; revision-keyed object hierarchy, path-block hierarchy and bounded spatial queries |
| [pen.rs](../src/pen.rs) | `PenType`, `PenStyle`, `PenPreset`, `Presets`; validated style library and lifecycle |
| [settings.rs](../src/settings.rs) | `Preferences`, `DrawingPreferences`, `Theme`; migration, validation, eframe storage adapter |
| [pdf.rs](../src/pdf.rs) | In-memory `encode`/`decode` for blank PDF 1.7 and named edit attachment |
| [storage/mod.rs](../src/storage/mod.rs) | Shared `Entry`, `Folder`, `Loaded`; cfg-selected storage adapters |
| [storage/native.rs](../src/storage/native.rs) | `Workspace`; selected-root capability, load/scan/create, `write_new_in` |
| [storage/web.rs](../src/storage/web.rs) | Async import/export fallback and `Event` completion messages |
| [web_pressure.rs](../src/web_pressure.rs) | WASM-only primary-pen PointerEvent bridge; `install`, `inject` |
| [ui/mod.rs](../src/ui/mod.rs) | Presentation modules and `Action` routing contract |

`document`, `drawing`, `object`, `pen`, `selection`, smoothing and clipping operate
without egui or filesystem/browser APIs. `settings` includes framework storage;
it is not a pure domain module. `canvas` deliberately combines input and egui
rendering. `storage/web` also takes an egui context to wake the app on completion.
These are current boundaries, rather than the proposed directory tree in older docs.
`index.html` also confines Ctrl/Cmd+A/D browser defaults to the canvas and cancels
native drags originating on it: otherwise browser page selection/bookmark behavior
can steal the editor's drag/release stream. It does not suppress Copy/Cut/Paste,
text-agent input shortcuts or incoming external dragover/drop events.

## Bootstrap, state and frame lifecycle

Native `main` calls `eframe::run_native` with a XiToc title/app id, 1100×760
initial viewport and 480×360 minimum. It explicitly enables normal decorations
and resizing and supplies the bundled SVG-derived application icon. Linux adds
only winit's Adwaita client-side decoration feature; eframe's X11 and Wayland
backends remain enabled. WASM `main` starts a local
async task, finds `#xitoc-canvas` in [index.html](../index.html), starts `WebRunner`,
and installs the pen bridge. Startup removes the loading status on success or
shows a WebGL-related failure message. [Trunk.toml](../Trunk.toml) builds locked
Rust dependencies; local URLs use `/`, Pages builds override this with `/XiToc/`.

`XiTocApp` implements eframe 0.37's `App::ui`, not the older `App::update` API.
`ui` calls `show`, then `persist_preferences`; `save` stores application
preferences, **not notes**. `persist_egui_memory` returns false. On WASM,
`raw_input_hook` injects queued pen samples before the shared controller runs.

Main app state comprises:

- Application preferences, Settings dialog, write-permission guard/warnings and
  a preference-change timestamp.
- Explorer `Folder` tree, selected creation folder, open `Vec<Opened>`, active
  tab index, creation dialog and status text. Each `Opened` has original `Loaded`
  bytes/document and a separate `Editor`.
- Chrome/tab presentation state and pending close/workspace/quit confirmation.
- Native `Option<Workspace>`, or WASM session `browser_files` plus an mpsc
  sender/receiver for async import/export completion.

`show` polls browser events, guards native close requests, applies the theme,
builds menus/status/Explorer and the document area, dispatches actions, then shows
creation/Settings/discard dialogs. Settings or pending discard disables the
underlying editor. Canvas shortcuts defer when egui text input is focused.
Switching tabs finalizes active ink/erase gestures; transient selection transforms
are cancelled by `Canvas::finish`.

## Documents, identity and storage

### Semantic data versus editor session

`DocumentData` schema 1 has private `schema_version`, UUID `document_id` and
`layout`. Kind derives from `Layout`; there is no independently mutable type
switch. `blank(Page)` creates one 210×297 mm A4 page. `blank(Whiteboard)` creates a
viewport centered at zero, zoom 1, with grid enabled. Validation currently permits
only one default A4 page or valid Whiteboard settings (zoom 0.1–8).

`Document` wraps data, a `Location` string and an `external` read-only marker.
Paths are locators, not native-note identity. `Loaded` retains original bytes as
`Arc<[u8]>`; cloned browser cache/tab entries share the byte buffer. An external
PDF without XiToc metadata receives a fresh Page `DocumentData` on decoding; that
classification UUID is temporary and is not a persistent identity from the file.

The `Editor` owns its own viewport/grid/navigation and `Canvas`; `Canvas` owns
`Drawing`. Ink is not a field in schema-1 `DocumentData`. Changing camera, grid,
selection or pen does not update the PDF attachment. There is no saved-ink revision.

### Creation and opening

Native actions call `Workspace::choose/open`, `scan`, `load` or `create` through
`app.rs`. `pdf_filename` validates a single portable filename (including reserved
Windows names); creation chooses type once. `create` encodes blank data and
publishes a fully written file without replacing an existing filename.
`open` deduplicates tabs by location and refuses to replace dirty ink when source
bytes changed. Native `refresh` rescans and follows uniquely matched document
UUIDs after external moves. Missing/ambiguous/unreadable clean tabs can close;
dirty tabs are retained even if source files changed or vanished.

Native storage uses `cap_std::fs::Dir` rooted at the user-selected directory.
Relative paths reject traversal/non-normal components and symlinks; subsequent
IO remains capability-relative. Scans are synchronous, capped at 4096 entries and
32 nested levels, skip symlinks, require UTF-8 names and decode discovered PDFs
to classify them. `write_new_in` writes a unique temporary file, syncs bytes,
atomically hard-links the destination with no-clobber semantics, removes the temp,
and syncs the directory on Unix. This is **new blank-file publication**, not an
implemented atomic update/save mechanism. Unsupported hard links fail safely.

Web uses `rfd::AsyncFileDialog`, `spawn_local` and channel events. Import checks
file size before reading its ArrayBuffer, decodes it and adds a flat session entry;
duplicate names are rejected. Creation builds blank bytes in memory and requests
export. Export writes original bytes through the dialog adapter. Completion means
the dialog/write path completed; the status explicitly asks users to confirm any
browser download and does not certify permanent storage. No directory handles,
recursive disk scanning or note uploads exist. Closing/reopening session tabs can
reuse original bytes; browser reload loses the session list and ink.

### PDF boundary and data safety

`pdf::encode` uses `pdf-writer` to emit one blank A4 page and an EmbeddedFiles name
tree entry `XiToc/document.json` containing schema-1 JSON. Whiteboards also use this
finite blank A4 viewer fallback. `decode` uses strict `lopdf` parsing, rejects
unsupported/encrypted/corrupt input, validates metadata and detects duplicate
attachments. Limits are 16 MiB input/parser decompression, 64 KiB edit payload,
and attachment traversal depth 16/budget 256 nodes.

Without the attachment, readable PDFs classify as external Page documents.
Recognized metadata is still read-only unless the codec's conservative blank-page
check succeeds: one page, an empty content stream and no `Annots` entry. This is
not general PDF graphics rendering or proof that arbitrary third-party edits
preserve XiToc data. Unknown schema/fields are errors, not silent blank fallback.

`Drawing::dirty` tests whether committed ink is nonempty; `Canvas::dirty` also
includes active pen samples. Thus returning to empty ink returns to the blank
baseline. Dirty close/workspace/quit paths prompt before discard; WASM publishes
`xitocHasUnsavedChanges` for `beforeunload`. Forced termination or suppressed
browser prompts can still lose ink. No recovery journal, note autosave or PDF ink
save is implemented. M2 must version the complete editable snapshot and emit
matching visible graphics/resources and edit data inside the same PDF.

## Coordinates and ownership

Page geometry is millimeters; stroke points/widths use PDF points (72/inch),
converted by `POINTS_PER_MM = 72 / 25.4`. `Surface::Page(usize)` is explicit
page-local ownership; `Surface::Canvas` is Whiteboard ownership. Page ownership
is never inferred from position. Page indices are not stable PageIds for future
page reordering.

`drawing::Transform` maps document points to logical screen points:

```text
screen = origin + (document - center) * scale
```

Subtracting centers in f64 before egui f32 conversion preserves local precision
far from Whiteboard origin. This view transform is separate from object placement:

```text
world = position + R(rotation) * scale * D(reflected) * (local - origin)
```

`Placement` retains raw stroke coordinates and uses a positive uniform scale
(1e-4–1e4), finite radians and two local-axis reflection flags.
`D(reflected)` is diagonal: each reflected axis contributes −1, otherwise +1. `then` composes around a raw reference point;
`inverse` maps partial-erase survivors back to local coordinates. Ink width scales
with placement. `ObjectBounds::placed` encloses all four transformed corners.

`Editor::pages` fits paper width with margins (210–794 screen points before zoom),
uses a two-axis `ScrollArea`, and clips each surface to its A4 rectangle. Page zoom
changes paper size/layout; it does not implement the same pointer-anchored camera
formula as Whiteboard. `Editor::whiteboard` uses camera-centered transforms,
Hand/Space or optional middle-button pan and pointer-anchored zoom. Both consume
egui zoom deltas (Ctrl/Cmd-wheel or pinch), clamped to 0.1–8. View controls zoom
around the viewport center. Navigation is session-only.

## Drawing pipeline

### Input and stroke capture

`Canvas::begin_frame` guards cumulative frame number, updates selection, processes
focus-aware commands and finishes ink if focus/UI enablement is lost.
`surface` processes ordered egui events once per surface/frame and checks clip
rect, top UI layer, tool, Space state and ownership before starting a gesture.
Primary pointer-down creates `Stroke::new`, captures effective pen type/RGBA/
width/pressure response and `AdaptiveV1` smoothing strength, then appends its
first logical `InkPoint`. Moves and release pass through `sample`; release
samples its final position before finishing. Page excursions end ink rather than
bridging margins. `end_frame` catches releases outside a visible surface.

Raw `InkPoint { position: [f64; 2], pressure: Option<f32> }` samples remain editable.
`None` means unavailable, including mouse; zero is a real pressure measurement.
`normalize_pressure` clamps finite input to [0,1], rejecting invalid numbers.
Native Touch events pair force with the primary contact's pointer stream and
exclude secondary-contact force. WASM's JS bridge captures primary pen
PointerEvents, prevents duplicate compatibility input, queues pressure/position,
wakes repaint and converts samples through `pen_events`/`raw_input_hook`.
Mouse and ordinary touch remain on eframe's path. Linux/macOS native force falls
back to constant width; Windows has a source-verified winit force path, without
hardware certification. See [PRESSURE_INPUT.md](PRESSURE_INPUT.md).

### Smoothing and pressure

`Stroke::path` dispatches `Smoothing::Legacy` midpoint quadratics, `PolylineV1`
explicit survivor paths, or `AdaptiveV1 { strength }`. Adaptive smoothing uses a
local convex three-point filter and trimmed quadratic joins. Smoothing fades at
sharp turns toward 75 degrees; endpoints stay exact, and 0% preserves raw input.
`Preview::update` only revisits the bounded trailing vertices and returns the
first changed path offset. Pressure follows the same interpolation weights.
Release uses the preview geometry rather than a different fitting algorithm.

`PressureStyle::factor` computes `1 + strength * (minimum + (1-minimum)*p - 1)`
with percentage settings normalized to fractions. Missing/disabled force uses 1.
Actual width is captured nominal width × placement scale × pressure factor.
Original pressure samples and captured response remain independent of later preset
changes. Legacy semantic samples have defaults; JSON round trips are tested, but
these are not PDF ink round trips.

### Presets and rendering

`PenStyle` captures type, RGB, width, opacity, smoothing and pressure.
`Presets` holds at most 32 stable-ID entries and selected ID, including five
editable/reorderable defaults (Black/Blue/Red Monoline, Highlighter, Pressure).
Only custom entries may be deleted. `effective_pressure` enables force thickness
only for Pressure Pen. The toolbar applies the selected style for subsequent
strokes; pointer-down snapshots insulate active/existing ink from preference edits.

`Cached` retains the document-space path and interpolated pressures across style
changes. Its mesh key covers view, DPI, base width, pressure response, nib and
coverage mode. Color and alpha updates within the same coverage mode tint the
existing vertex coverage. Width, pressure or nib changes rebuild only affected
stroke outlines. Rotation previews reuse the tinted base mesh until its key or
tint changes. Rounded opaque ink keeps incremental 128-segment chunks.
Wide round ink uses tangent strips and exposed, antialiased arcs for caps and
joins, including pressure changes. Thin strokes retain egui's inexpensive
atlas-backed circle path. The view mesh reduces center/radius samples with
a combined 0.2 physical-pixel tolerance, while hit testing and erasing use
the full path. Chunk bounds suppress offscreen submissions.

`ink_tiles.rs` retains translucent ink coverage per stroke in 128-point
screen tiles aligned to physical pixels. It promotes immutable path batches
to stable polygon unions and rebuilds the geometry only in tiles touched by
the old or new smoothing tail. Padded polygons allow the antialias fringe
to continue at tile edges. Disjoint tile meshes apply the stroke’s alpha once per covered pixel and
share the canvas scissor for batching. A different stroke has independent coverage
and composites in document order. Completion drops the working polygons
and keeps the exact displayed meshes. Color or opacity inside the same
coverage mode updates retained vertex alpha. View, DPI, viewport or
geometry-style changes replace the affected tile cache. Undo and deletion
prune stroke caches. Transformed previews and partial erase previews use
the whole-stroke union in `ink_mesh.rs`. Highlighter hit envelopes remain
conservatively rounded.

`Drawing::formatting_strokes` resolves unlocked stroke descendants of selected
roots in the current group scope. `StrokeStylePatch` edits one appearance field
at a time. Style snapshots share raw samples by Arc, which serializes as the
same sample array. The journal keeps exact before/after snapshots and selected
roots. Continuous pointer edits merge their slot changes, including updated
ancestor bounds, and a drag back to the starting values drops the history entry.
`ui/stroke_controls.rs` uses the shared picker and slider styling.
`Canvas::object_format_controls` places the stroke menus in the same contextual
selection toolbar as shape, image, and text formatting. Pen presets continue
to supply defaults for new strokes.

Move/resize use egui's existing translation/scale layer preview. egui's layer
transform cannot rotate, so `Cached::paint_rotation` reuses base tessellation and
transforms only vertex positions once per changed preview frame. It does not
resmooth or clip paths per pointer event. `RotationPreview` keys the transformed
meshes by placement/view/DPI; idle frames reuse the same Arcs, and mutable mesh
capacity is reused when the renderer releases the prior frame. A renderer-held
Arc may require a copy on the next changed frame. Culling encloses all transformed
bounds corners. Commit rebuilds only affected committed-object geometry; cancel
keeps base meshes and releases visible preview meshes on the next ordinary paint.

### Erasing

Both modes use screen-point eraser radius divided by view scale, plus visible ink
width in the narrow phase. `EraserIndex::sync` builds a revision-keyed hierarchy
from conservative transformed raw-point bounds. Queries filter by surface and
swept bounds before cached-path tests; empty distant movement avoids full path scans.

Whole-stroke erasing accumulates touched IDs and hides them during preview;
`hit_stroke_path` handles pressure-aware swept hits. Release calls `Drawing::erase`
once. Partial erasing lazily creates `PartialCut` with an index over blocks of
16 rendered segments. `clip_tapered` analytically intersects the swept capsule
with variable-width segments; `Cuts` merges scalar path intervals. Preview only
rebuilds affected mesh chunks. Release creates fragments once, maps endpoints
back through placement inverse, tags them `PolylineV1`, and assigns fresh UUIDs.
Fragments retain captured style and interpolated pressure. `replace_partial`
validates and journals one replacement; undo restores original IDs/raw samples,
redo restores the same fragments and order. No raster flattening occurs.

### From pointer movement to visible ink

```mermaid
flowchart TD
    A[Native pointer or touch through eframe] --> D[Ordered egui input events]
    B[Browser primary pen PointerEvents] --> C[web_pressure queue and raw_input_hook]
    C --> D
    E[Browser mouse and touch through eframe] --> D
    D --> F[XiTocApp::show calls Editor::show]
    F --> G[Canvas::begin_frame and surface]
    G --> H[Transform::to_document and sample]
    H --> I[Active Stroke raw InkPoint samples]
    I --> J[update_preview and smoothing::Preview::update]
    J --> K[Cached path and pressure; invalidate trailing mesh chunks]
    K --> L[Canvas::paint and Cached::prepare_meshes]
    L --> M[egui painter meshes through eframe Glow]
    I --> N[Release or finish]
    N --> O[Drawing::add and Command journal]
    O --> P[Committed Arc Stroke; existing preview cache retained]
    P --> L
    O --> Q[Dirty tab and discard guards]
```

Drawing never passes through PDF encoding in this flow. Erasing and selection
consume the same document paths/caches through their own gesture handlers.

## Objects, selection and history

`CanvasObject` provides identity, document/surface, local/world bounds, placement,
object type, point hit testing and normalized local-bound anchors. `ObjectId` is a
UUID alias. `ObjectType` and tagged `ObjectSnapshot` dispatch Stroke/Shape.
`Drawing::items()` is the one canonical `Vec<ObjectSnapshot>` in back-to-front
z-order, each variant holding an Arc to immutable content. The same Replace/Erase
journal restores mixed order, IDs and data exactly. `Drawing::strokes()` is a
read-only derived vector of the same stroke Arcs for the existing ink renderer,
erasers and regression fixtures; it owns no independent order/history. A derived
live-ID set validates identity efficiently. Append commands and the ink view have
an incremental fast path; other committed edits refresh derived references.
`objects()` is a trait-object view, `object(id)` currently performs linear lookup,
and `set_z_order` changes the canonical sequence in one command. Normalized local
anchors resolve through Placement, including rotation/reflection, without connector
relationships/routing.

`Shape` stores stable ID/document/surface, shared Placement, typed Box geometry
(kind, positive dimensions, corner radius) or Segment geometry (local start/end,
optional Arrowhead length/width). ShapeStyle captures optional fill RGB, independent
fill opacity, border RGBA/width and Solid/Dashed/Dotted style. Position and rotation
live in Placement; z-order lives only in the canonical sequence. No fake strokes,
raster content, shape-only journal or connector targets are created. Serialization
uses the shared tagged snapshot/clipboard; validation rejects unknown variants,
invalid dimensions/styles/placements and page escape. M2 remains blank-only.

Shape contours are derived f64 vectors: adaptive curves, convex fill boundaries,
and separate line shafts/arrowhead triangles. Curve bounds are analytic; polygons
and arrowheads use their actual transformed vertices (circles retain tight bounds
after rotation). Rendering caches tessellated Arc
meshes by semantic shape, Placement preview, view and pixel density. Idle frames
reuse meshes. Translation/proportional-scale previews share the ink graphics-layer
transform and retain base shape meshes, including return-to-start frames; rotation
and intrinsic edits retain the geometry preview path. Curves use a stable 0.01-world-point chord tolerance, with bounded
segment counts. Region/hit adapters use 0.025-document-point contours. Filled
interiors participate in picking/crossing; no-fill interiors do not. Lines/arrows
use shaft/head geometry rather than their bounding rectangle. The existing index
implementation supplies both mixed-object broad phase and its specialized ink
queries; exact variant adapters retain pressure-aware cached ink behavior.

Shape drafts belong to Canvas input, not the document. A >=3-screen-point drag
normalizes boxes; release inserts/selects one semantic object. Clicks/degenerate
boxes insert nothing. Escape/focus/view/tool changes cancel drafts. Shift constrains
boxes/circles and segment angles to 45°; Circle stays circular. Selected singleton
shapes expose local box corners or two endpoints, evaluated through placement.
Only these visible local handles participate in singleton shape resizing; legacy
axis-aligned group corners must not intercept body movement. Handle edits preserve
the initial pointer-to-handle offset and derive targets from the immutable source
plus the document-space pointer displacement, just like shared body movement.
Box corner edits change intrinsic dimensions independently; Shift preserves aspect
ratio. Circle and mixed-group/handwriting resize stay proportional. Endpoint edits
preserve direction, arrowheads, ID and style; Shift snaps to 45° about the fixed
endpoint. Every completed shape edit uses `replace_shape` in the same journal.
Page candidates keep source ownership and reject invalid geometry; previews retain
the last valid page candidate. Shapes remain selectable/manipulable after any tool
handoff. Ink erasers remain ink-only; shapes use selection Delete/Cut.

`selection.rs` stores transient IDs, scoped surface and derived bounds; it is not
saved content. `Canvas::pick` in `canvas_selection.rs` queries the hierarchy and
checks cached pressure envelopes, taking the highest vector index. Selection
click tolerance is 4 logical screen points converted by zoom; Shift adds and
Alt subtracts. Lasso uses a closed even-odd polygon and requires full rounded
pressure-envelope containment; boundary touch/crossings are excluded. Concave and
self-crossing cases use segment/edge tests, not only bounds. The gesture caps at
4096 vertices; overly complex/degenerate/cancelled gestures do not alter content.

The top toolbar has one Selection button and a Rectangle/Lasso mode dropdown.
`Canvas::selection_mode` is per-tab transient state, default Rectangle; returning
to selection recalls it. Existing internal `Tool::Select`/`Tool::Lasso` values
serve as mode dispatch, sharing click/move/resize/rotate handling. `Rectangle`
gestures reuse `EraserIndex::query_rect` and cached transformed paths/pressure.
`rectangle_matches` tests complete envelope containment for nonnegative horizontal
displacement, or tapered segment intersection with rectangle edges for negative
displacement. Endpoint direction changes recompute the live candidate highlight;
vertical direction is irrelevant. The candidate vector reuses capacity. Only
pointer samples run exact tests; release commits membership without geometry
mutation/history. Future content adapters must supply their own exact region
geometry through this shared object-ID/selection pipeline, as for lasso.
Modifiers are captured at pointer-down (Alt subtraction before Shift addition).
Handles take priority, with Alt bypassing them; unmodified ink drag moves the
selected group or selects/moves a new target in either mode. Empty clicks clear
on release; lasso stays active after release. See UI_DESIGN for feedback tokens.

Move/proportional corner-resize gestures preview cached geometry without changing
committed objects on every pointer move. Release commits one `transform_objects`
transaction, retaining IDs, raw ink and style. Escape cancels a gesture without
committing it. It preserves membership when cancelling rotation or an image
transform so the original overlay returns. Focus loss or view changes also
cancel previews while retaining membership. Canvas Escape defers to text input
and open popovers.

Selection caches an oriented editing frame from local bounds and placement.
The canvas uses that frame for the outline, collective resize targets, ring,
and pivot. Box side grips edit local width or height about the opposite edge.
The contextual bar uses a screen-aligned envelope of the frame for layout.
A rotation captures its frame, pivot, pointer angle, view, revision and selected
snapshots in a DragSession. It unwraps the pointer angle, applies the same delta
to content and frame, and leaves only the ring visible during the drag. Outline
and resize grips return on release. Connector routing shares the same delta.
Page rotations keep the last valid preview inside the source page.

Double-click the rotation handle to reset in one undoable transaction. A
singleton resets about its visual center. A mixed selection uses the bottommost
selected root with placement as its angle reference and rotates the entire set
by one inverse angle. A group's orientation is explicitly journaled, so reset
preserves each descendant's orientation relative to its group. Edit and context
menus still offer 15-degree rotation steps for keyboard access.

Horizontal/vertical flips use the same `Drawing::transform_objects` batch command.
Their common pivot is the selection's document-space bounding-box center. A world
reflection composes onto each object's placement, mirrors group positions and
reverses previous rotation handedness for an odd reflection. It never negates
width/scale or rewrites raw points. Inversion, bounds, hit tests, anchors,
clipboard and local-space partial fragments all use the extended Placement.
Old semantic snapshots default missing reflection flags to false; unreflected
clipboard snapshots omit the optional field. Older apps reject reflected snapshots
as an unknown field rather than silently dropping the reflection. PDF schema 1
is unchanged; ink remains memory-only.

The shared Edit/context menu groups existing rotation steps and new flips under
Transform, disabled without selected editable objects. Canvas context registration
also runs for Pen/Eraser/Hand: right-clicking ink activates the remembered selection
mode, preserves selected groups or replaces membership for an unselected target.
Right-clicking empty canvas preserves membership/content. eframe 0.37's canvas-only
`contextmenu` handler prevents the browser default. No duplicate transform engine
or new drawing toolbar is introduced. Flip failures leave history/content intact
and report page/coordinate limits; only affected cached objects are invalidated.

Implemented text instead uses readable-glyph reflection; see the text section
below for the documented center/orientation policy. Future groups must apply the world delta once
to each descendant; connector endpoints retain object IDs/local anchors and derive
world positions via Placement. Routing/free endpoints and relation-aware group
journals need future adapters; no such object types are currently implemented.

Handwriting always resizes proportionally, including off-axis drags and Shift;
nominal width scales uniformly with the centerline, preserving pressure response.
The longest ink extent cannot shrink below 1 logical point (already smaller ink
cannot shrink further). Nonuniform resize is intentionally unavailable for ink;
future box-like content can define a different resize policy without changing the
shared gesture/journal contract. Arrows nudge by 1 logical point, Shift-arrows by
10; text/popover focus, other modifiers and active drags retain input priority.

Copy/cut/duplicate/paste use the same `ObjectBundle` with tagged snapshots and version
1 with explicit Stroke/Shape tags (older clients reject Shape). Validation caps payloads at 4 MiB, 512 objects and 200,000 raw points; it rejects
invalid geometry, duplicate IDs and unknown versions/variants. Paste remaps object,
document and surface identities, preserving style/order and fitting the target
page when needed. Clipboard data is transient interchange, not a native note file.
An egui-context session bundle supplements system clipboard text. Native menu
Paste requests a paste event then falls back after a short timeout; web menu Paste
uses the session bundle directly, while DOM paste can provide system payloads.
Cut publishes a validated session copy and system clipboard request before a
single deletion command. If capture/encoding exceeds limits, nothing is removed
and the preceding clipboard remains available. egui cannot acknowledge native
system clipboard durability, so the session fallback is the reliable app copy.
Native Cut events and Ctrl/Cmd+X are deduplicated within a frame.

`Drawing` owns an unbounded command vector, cursor and monotonically changing
revision. Private `Command::{Erase, Replace}` retains affected object snapshots/Arcs
and indices. Replacement supports partial erasing, batch insertion and transforms;
z-order replacement retains its affected interval. Undo/reapply use linear
compaction/backward insertion to restore exact sequence. New commands truncate
redo. There is one history per open editor, not an application-global or separate
selection history. `Canvas::undo/redo` finalizes ink first, prunes obsolete caches
and refreshes selection. Revision changes invalidate derived indexes. History and
selection are not persisted.

## GUI composition and application preferences

| Presentation source | Actual role |
| --- | --- |
| [ui/chrome.rs](../src/ui/chrome.rs) | Menu/status chrome, theme/Explorer controls, welcome state |
| [ui/explorer.rs](../src/ui/explorer.rs) | Recursive real `Folder` tree projected into virtual Pages/Whiteboards, selected creation folder, file/error actions |
| [ui/tabs.rs](../src/ui/tabs.rs) | Horizontally scrolling typed tabs, activation/close, dirty marker, tooltip and visibility state |
| [ui/toolbar.rs](../src/ui/toolbar.rs) | Fixed top toolbar directly below tabs: Selection with Rectangle/Lasso dropdown, Hand, Shapes picker, presets, preset editor, eraser, history, view/export overflow |
| [ui/drawing_controls.rs](../src/ui/drawing_controls.rs) | Shared preset/style and eraser-radius widgets used by Settings and toolbar |
| [ui/shape_controls.rs](../src/ui/shape_controls.rs) | Shared property-patch widgets for contextual toolbar, Format submenu and creation defaults |
| [ui/settings.rs](../src/ui/settings.rs) | Scrollable modal General/Appearance/Drawing/Input Devices sections |
| [ui/selection_controls.rs](../src/ui/selection_controls.rs) | Shared menu state/actions and constrained contextual Duplicate/Delete/Shrink/Grow controls |
| [ui/dialog.rs](../src/ui/dialog.rs) | Named, typed creation dialog and validation feedback |
| [ui/style.rs](../src/ui/style.rs), [ui/icons.rs](../src/ui/icons.rs) | Central light/dark tokens/dimensions and original painted vector icons |

Explorer categories do not create directories or duplicate PDFs; both retain real
folder hierarchy, including empty folders. Mutation controls for rename/move/delete
are not implemented. `ui::Action` returns coordination requests to the app; widgets
also directly modify transient editor/preferences where appropriate. No UI widget
performs filesystem or PDF IO. Whiteboard grid/paper backgrounds are painted in
`Editor`, handwriting/selection in `Canvas` and its private selection adapter.

`Preferences` schema 5 persists separately under `XiToc/preferences` in eframe
storage (native app data, browser localStorage). Versions 1–4 migrate, preserving
legacy ink configuration as a Migrated pen. The app debounces changes while
Settings is open and flushes on close/normal save hooks; a malformed/future blob
is preserved until an explicit preference change. Storage warnings are surfaced;
browser read-back detects blocked/quota failure, while native eframe storage
cannot report durable disk success through its trait. Workspace paths, note ink
and camera are not preferences. No user account or remote note service exists.

## Tests, CI and practical navigation

Rust tests live in `#[cfg(test)]` source modules. There is no standalone `tests/`
integration suite. Many unit-module tests are cross-component integration tests:
synthetic egui frames feed actual pointer/force/key events, app tests open real
temporary workspaces, storage tests inject IO failures and PDF tests write with
`pdf-writer` and parse with `lopdf`. [selection_tests.rs](../src/selection_tests.rs)
is included by the private selection adapter via `#[path]`; it is not a second
editor implementation. Tests assert cache Arc reuse, index pruning, exact history,
legacy decoding, clip geometry, ownership, layout/focus and discard behavior.

The M1.12 source has 299 Rust tests: 289 normally run and ten ignored
release benchmarks (whole erase, partial document, partial geometry, smoothing,
indexed lasso, rectangle selection, multi-stroke rotation preview, multi-shape movement preview, nested-group movement preview, and cached snapping queries). Historical recorded results are in TEST_PLAN, not proof of hardware
latency or a fresh run of every platform. [scripts/test_release.py](../scripts/test_release.py)
adds Python unittest fixtures for archive completeness, corruption/path safety,
CPU headers, executable bits, manifest/tag matching and Cargo metadata discovery.
Header fixtures do not prove that binaries launch. The Selection/Lasso follow-up
adds controller regressions for idle/live-lasso Escape, zoom/pan hit envelopes,
Page versus Whiteboard boundaries and drawing-tool handoff.
[manipulation_tests.rs](../src/manipulation_tests.rs), included by the same selection
adapter, covers rotation, snapping, full turns/far coordinates, cache reuse,
page/nudge policy, constrained off-axis handwriting resize, Cut/Paste failure and
cross-document history/focus regressions, plus a release preview benchmark.
[flip_tests.rs](../src/flip_tests.rs) adds reflection/history/property/clipboard/eraser
and right-click regressions; `object.rs` covers reflected composition/inversion and
legacy snapshots, and `ui/selection_controls.rs` verifies submenu routing.
[shape_tests.rs](../src/shape_tests.rs) covers all forms through real controller input,
mixed order/selection/history/clipboard, shape handles, cancellation and idle mesh
reuse; `shape.rs` adds pure geometry/semantic validation fixtures.

| Workflow | Trigger and checks |
| --- | --- |
| [ci.yml](../.github/workflows/ci.yml) | Push/PR/manual: Linux/Windows/macOS fmt, locked Clippy with warnings denied, tests, native build; Linux wasm32 check and Trunk release build for `/XiToc/` |
| [pages.yml](../.github/workflows/pages.yml) | Main push/manual: WASM check, Trunk build, Pages artifact; deploy job restricted to main, Pages/id-token permissions isolated from build |
| [release.yml](../.github/workflows/release.yml) | Version tag/manual tag: validate Cargo metadata/tag, fmt/Python tests; native tests/Clippy/release builds for Windows x64, Linux x64, macOS arm64/x64; verify all archives then create draft, verify assets and publish |

PR CI does not run interactive browsers, physical stylus tests, Python packaging
tests or ignored benchmarks. Packaging tests run in release preparation. Pages
builds are not note storage or cloud upload. Release archives are unsigned
standalone executables, not installers/.app bundles. See [scripts/release.py](../scripts/release.py).

For code exploration, follow `main → XiTocApp::show → Editor::show → Canvas::surface`.
For geometry changes, read `Stroke::path`, smoothing/clipping, `Cached` and the
regression tests together. For persistence work, start at `DocumentData::validate`
and `pdf::encode/decode`; do not mistake clipboard serde or retained original PDF
bytes for a complete saved document.

## Documentation audit findings

The audit compared code and tests with the existing milestone documents. Corrections
in this change are documentation-only; old performed-verification records and
screenshots remain attributed to their original milestone.

| Earlier documentation claim or ambiguity | Source-based finding and resolution |
| --- | --- |
| ARCHITECTURE's proposed `lib.rs`/`domain/` tree looked like a source map | Actual binary uses flat modules; proposal is now explicitly labeled and linked to this guide |
| ARCHITECTURE suggested evaluating lopdf and described full saves in present tense | lopdf already implements the blank-only reader; full ink save/update and browser directory permissions are future work |
| PRODUCT/README still put selection in M6 or called it disabled | M1.4 enables Selection/Lasso and transformations; current passages corrected |
| PRODUCT listed pressure/partial erasing as future and autosave/save without a current boundary | Force paths and both erasers exist in memory; note autosave, recovery and ink persistence do not |
| README/PRODUCT described the removed Ink control and independent per-tab pen settings | Current toolbar and Settings share application preset state; active strokes capture style, eraser radius is per-tab |
| README called theme session-only | Preferences persist it independently of notes |
| ROADMAP said mouse pressure defaults to 1.0 | `InkPoint` uses None; fallback width is constant, not invented hardware force |
| CREATIVE_TOOLS described intersection lasso | Implemented rule requires full strict envelope containment; touch/crossing excludes strokes |
| Generic zoom descriptions suggested identical pointer anchoring | Whiteboard uses camera anchor math; Page zoom changes paper layout in its ScrollArea |
| M0_REVIEW described two source files and an editor mode toggle | Correct historical record, now explicitly labeled historical, not current architecture |
| TEST_PLAN's general checklist looked like all features were tested/implemented | Added scope note; ink PDF round trips, multipage and browser directory acceptance remain future gates |
| Older milestone scopes/counts appeared alongside newer ones | Retained as historical records, with this guide for current behavior and DEVELOPMENT_LOG for attribution |

Additional roadmap prose still intentionally states future requirements. In
particular PDF_FORMAT's example full edit payload is conceptual, not the
schema-1 `DocumentData` accepted by code. UI_DESIGN is a specification plus milestone
interaction contract, not evidence of hardware behavior. The development log
preserves the superseded floating palette rather than treating its screenshots as
current design. See the decision record's audit follow-ups for architectural risks.

Useful verification commands (run selectively for the change being made):

```sh
cargo fmt --all -- --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked --all-targets
cargo build --locked
cargo check --locked --target wasm32-unknown-unknown
trunk build --release
cargo test --locked --release -- --ignored --nocapture
python3 -m unittest discover -s scripts -p 'test_*.py'
```

For this documentation audit, validation checks documentation links, recorded
symbols/test inventory, source/history agreement and the documentation-only diff.
Historical successful application checks above are not presented as fresh runs.

[shape_drag_tests.rs](../src/shape_drag_tests.rs) exercises pointer sequences across
all forms, document kinds, zoom/pan, rotation, mixed selection, cancellation and
history, and asserts mesh reuse and graphics-layer pointer tracking. Its ignored
release benchmark moves 1,000 ellipses without rebuilding their base meshes.


### Persistent selection drag and preview clipping

`SelectionGesture::Transform` owns a `DragSession`: frozen IDs, Arc-backed source
snapshots, view transform and document revision, alongside the original pointer,
surface, bounds and current common Placement. Input never re-hit-tests a running
session or restarts it on another press. Every update uses current document-space
pointer minus original pointer, including coalesced/large jumps. Rendering and
commit use the session's frozen IDs. A changed view/revision cancels safely;
Whiteboard navigation is blocked during gestures. Canonical geometry changes only
on one validated release transaction; source comparisons are linear at commit,
not repeated for each pointer update.

The cached ink/shape preview painter uses `set_clip_rect(inverse * viewport)`.
`with_clip_rect` would intersect this layer-space rectangle with the original
screen-space clip, making selections progressively disappear as they move.
Culling is purely visual; offscreen members remain in the session. The renderer
submits newly visible source meshes against the inverse viewport and egui applies
the common graphics transform exactly once.

`PointerGone` is hover loss, not a release. eframe 0.37 web already receives held
mouse movement and pointer-up on document; no competing mouse capture/move handler
is added. Explicit TouchCancel, WindowFocused(false), focus loss, Escape or a lost
button state without release cancel previews; explicit release samples its final
position and commits even when outside the canvas. The browser bridge forwards
non-pen `pointercancel` through its existing cancellation queue because eframe
has no mouse pointercancel listener. Pen capture/pressure behavior is unchanged.


### Shape formatting (M1.5 slice of #24)

`ShapeStyle` stores optional RGB fill, byte fill alpha, RGBA border, positive
0.1–24 pt border width, Solid/Dashed/Dotted pattern, explicit `border_enabled`
and start-arrowhead flag. End heads retain existing Segment `head` dimensions;
rounded corner radius remains Box geometry. Old semantic styles default to an
enabled border and no start head. Contours include both independent heads;
rendering, bounds/hits and future export consume the same directed geometry.

`StylePatch` changes one compatible property. `Drawing::format_shapes` validates
and replaces selected Shape snapshots atomically in the existing journal, keeping
IDs, Placement, ownership, order, unrelated objects and ink intact. Unchanged
shapes retain their Arcs. Continuous pointer edits coalesce only for the same
widget/revision and exactly matching prior snapshots; undo restores the original
batch, including initially mixed values. No second history or formatting registry.

`ui/shape_controls.rs` supplies Fill, Border/Line, Width, Style, Opacity,
Arrowheads and More menus. It reports mixed compatible values explicitly. The
canvas selection toolbar and right-click Format submenu emit identical patches;
inside picker/slider interactions keep menus open. Toolbar width/clearance use
central tokens and wrap within the editor; drawing tools remain under the tabs.

`ShapeDefaults` in DrawingPreferences (additive schema-5 field) stores a captured
style, optional configured radius and new-arrow end-head preference. Missing
preferences use existing defaults. Settings → Drawing edits these independently
of selection; every shape draft captures them on press. Existing shape styles
never resolve through preferences. Shape/default serde is preparation for future
serialization, not PDF saving; the blank codec/schema is unchanged.


### Border-pattern correction

`stroke_pattern.rs::{PatternSettings,MeasuredPath}` owns pure f64 path measurement,
closed-period fitting, joined dash slices, even dot placement and bounded-density/
overlap policy. Parameters default to 8/4/5/2 pt (dash/gap/spacing/diameter), validate
0.25–256 pt and live in `ShapeStyle::pattern`, independent of border_width. New
StylePatch variants use the existing batch/continuous journal, preserving styles
through placement, geometry edits, duplicate/paste and undo/redo. Legacy semantic
styles default the missing field. Explicit dot size expands selection/cull bounds.

`shape_border.rs` is the shared presentation adapter for all outline types. Closed
contours no longer enter an open-line tessellator; joined dashes retain intermediate
vertices and use limited miter/bevel normals. Curve measurement is independent of
camera zoom/DPI; rebuilding still occurs only on cache-key changes. Geometry tests
check corners, cross-corner lengths, seam balance, dot spacing/overlap, bounds and
zoom/width independence; UI/model tests cover custom parameters and colors.

`ui/shape_controls.rs::color_control` replaces the nested root picker popup with
an inline RGB/HSV picker, alpha-aware preview and hex RGB input. The actual prior
WASM swatch click dismissed Fill without a usable picker. Inline selection keeps
parent focus/membership and commits color patches only on real RGB changes;
opacity remains independent. Pattern controls appear conditionally in Style.


## M1.6 straight magnetic connectors

`ObjectSnapshot::Connector(Arc<Connector>)` is distinct from Shape/Stroke and shares
the canonical vector order, CanvasObject protocol, spatial selection index and
Replace/Erase journal. It stores ID/owner/surface, source/target Endpoint,
Route::Straight, ShapeStyle and destination Arrowhead dimensions. Endpoint is Free
{position} or Attached {object_id, anchor: Port, last_position}; Port is Top/Right/
Bottom/Left in the target's intrinsic geometry. Cardinal ellipse/rounded ports lie
on the actual contour; triangle side ports use 25%/75% width at half height.
Placement maps those points through resize/rotation/reflection. Line/arrow shapes
and ink are not attachment targets. Self-links and cross-owner/surface links fail
validation; independent duplicate links are permitted. Coincident ends remain
valid relationships but suppress zero-length visible heads without losing style.

Drawing maintains derived ObjectId→slot and target→incident-connector indexes.
Append updates them incrementally; other commits/undo/redo refresh metadata along
with the existing ink view. Preview samples do not rebuild these indexes or clone
the document. Attached ends resolve from current shape previews, including frozen
group transforms and local corner edits; only affected cached connector geometry
changes. Committed shape replacements resolve incident endpoints inside the same
validated transaction. Last positions support bounds, detachment and clipboard,
never override the authoritative target/port relationship. Connector placement
is an identity protocol adapter over surface-coordinate endpoints; transforms act
on free endpoints or through selected targets, once, with unchanged logical style.

Deleting a shape detaches surviving incident ends at their last positions within
one indexed Replace transaction. Undo restores the shape, references and exact
order. HistoryEntry wraps the existing command with optional transient primary
selection IDs, so automatically updated connectors do not unexpectedly become
selected after undoing a node move/resize/delete. This is one shared history.

Clipboard inserts first remap every copied object ID. Internal copied attachments
refer to the new targets; endpoints referencing targets outside the copied bundle
become free at transformed last positions, also across documents. Validation
rejects incompatible internal targets. ShapeStyle/heads and all pattern values
are preserved. Moving a selected connector without its attached targets detaches
those ends; selected targets supply their own delta exactly once in mixed groups.

Canvas source ports are small circled pluses outside selected closed shapes;
connector endpoint rings edit attachments. Magnetic candidates use the shared
bounds hierarchy and exact contour narrow phase. A 16-screen-point snap tolerance
is independent of zoom; movement/port coordinates remain f64 document coordinates.
Hover loss does not cancel a held gesture; Escape, focus/contact cancellation,
view/revision changes or tool changes safely discard it. Shape bodies have pick
priority over connectors at overlaps; an explicitly selected connector's endpoint
handles retain editing priority. Rectangle/lasso and modifiers use the shared
adapters; formatting reuses the existing line widgets and property patches.

Only straight routing ships. #25 also requires orthogonal routes, so this slice
references it without closing it. A Route enum and shared polyline/pattern renderer
prepare later routing without implementing obstacles/labels/text or PDF saving.

## Advanced connector routing (M1.7 request, #25 completion)

`connector_route.rs` extends the existing Connector with Straight, Orthogonal
(optional manual Rail) and Curved (optional cubic control offsets) routes.
`connector.rs` keeps the stable-ID object/endpoints/styles and shared display
adapter. Free points and attached IDs/local ports remain authoritative. Attached
ends capture automatic/fixed preference and last resolved normal/AABB alongside
the existing point fallback; insertion/transform resolution refreshes these caches
from actual target geometry. Older endpoints default to fixed.

The local orthogonal router evaluates bounded L/Z and exterior-corridor candidates
against the two endpoint AABBs, scoring length, bends, interior crossings and
reversals. Exit stubs use transformed outward port directions. Aligned facing
ports collapse to one segment. It does not inspect unrelated obstacles. Cubics
use endpoint-relative controls, adaptive de Casteljau flattening at 0.01 logical
point chord tolerance, bounded subdivision and exact derivative arrowhead tangents.
One complete measured shaft feeds the existing dash/dot renderer; subdivisions
and elbows do not reset phase. Derived `ShapeGeometry::Path` (excluded from serde variants) is a rendering/hit
adapter, not a new connector storage system.

Contextual/right-click Format → Routing edits compatible selected connectors in
one Replace command. It exposes modes, separate automatic source/target anchors
and Reset Route. Diamond handles adjust an orthogonal rail or Bézier control.
Offsets are in document units: rail relative to endpoint midpoint, curve controls
relative to their respective endpoints. Endpoint updates retain manual offsets.
Reset clears the current mode's manual parameters. Clipboard/group transforms
retain parameters and existing ID-remapping policy.

Automatic ports minimize distance plus outward-facing penalty. A 20–40 point
improvement dead band preserves the current port. Gesture-only routing hints
retain that decision between frozen drag frames and final commit, then clear on
commit/cancel/history. They are not document edits or saved data. Explicit port
choices remain fixed; dropping onto a shape body away from a port chooses automatic
attachment. Existing persistent drag sessions and incident-edge index are reused.

Canvas caches derived route paths by resolved Connector equality, and existing
mesh caches handle view/DPI/style. Unaffected curves are not reflattened every
frame. Hit testing, rectangle/lasso and bounds consume the same derived paths.
Full obstacle avoidance can later replace the bounded corridor generator while
retaining endpoint/route/manual/style semantics. Labels are explicitly excluded
by #25; the future text-object milestone is not pulled into routing.

## Editable text boxes (#26 standalone slice)

`text.rs` owns reusable TextContent/TextStyle/FormatRun/ParagraphStyle and the
TextObject host. UTF-8 source uses Unicode scalar ranges matching egui; operations
snap to extended grapheme boundaries with unicode-segmentation. Sorted runs capture
independent family/size/bold/italic/underline/RGBA, preserve unrelated properties,
merge equal neighbors, and update on insert/delete/rich paste. Paragraph metadata
survives newline edits. TextLayout contains only Reflow/Scale behavior; width and
height remain invisible wrapping/manipulation bounds. Its compatibility reader
accepts the former box_style field, retains resize, and consumes known decorative
properties without painting or re-serializing them. Unknown layout fields fail.
Stable IDs/Placement/surface and Arc content retain the shared object protocol.

`text_layout.rs` builds mixed LayoutJob sections for display and the editable
custom TextBuffer. The buffer mutates semantic runs before every re-layout; egui
continues handling selection, caret, keyboard and IME. Normalized unit-DPI metrics
and scaled raster glyph mapping keep paragraph wraps/caret coordinates stable.
Paragraph alignment/spacing use document coordinates. Word-only justification
expands breakable space advances and moves subsequent glyph positions on eligible
wrapped rows. Last rows, single-word rows and unspaced scripts retain natural
spacing. Scaled glyph meshes, decorations, caret positions and hit-testing consume
the same canonical geometry; width changes recompute it. The host clears
egui's string-only undoer and routes rich undo through the existing object journal.

`text_fonts.rs` separates native fontdb discovery from portable family names.
Native catalogs deduplicate installed family names; providers lazily query
regular/bold/italic combinations, cache shared bytes and retain bundled glyph
fallbacks. Both metric and display services share the provider/cache. WASM uses
bundled Sans/Mono, CJK and emoji fallback, without system font enumeration or a
queryLocalFonts permission bridge. Font assets/licenses remain under assets/fonts;
M2 must embed/subset resources inside the canonical PDF before saved text is offered.

`canvas_text.rs` adapts selection/typing state, rich clipboard, IME, formatting,
font-browser previews and eight-handle resize sessions to Canvas. The session's
CCursorRange is the single retained selection, including direction and row affinity.
Before each edit pass the widget cursor is synchronized from it. Popup/browser
interaction uses a noninteractive editor with an inactive selection highlight;
egui's collapsed unfocused cursor cache is rehydrated afterward. Only genuine editor
input can update the session range. Focus is deferred until popups close.
Text controls patch the retained selected character range; no selection changes future typing
style only. Paragraph controls patch only paragraph metadata, including Justify;
they expose the individual resize mode as a layout choice. There is no decorative
Box UI/model/renderer; shape styling stays on shapes. Mixed attributes remain
visible. Font browsing freezes sources and the session range, previews without writes,
cancels exactly, and commits one operation. The virtual list loads visible font
names only; keyboard arrows do not reach the editor/canvas while it is active.

Local resize sessions freeze source/pointer/view/revision and survive hover loss;
release commits once. Reflow keeps font sizes and expands to fit text. Scale corners
preserve box aspect ratio and mixed-size proportions; edges reflow. Settings → Text
is persisted separately from documents, captured by new boxes; per-box mode changes
do not alter geometry. Group transformations continue sharing immutable content.
Rotated text retains the labeled unrotated editing overlay. Page clipping/scroll
and single-PDF save guards are preserved. XiToc session text paste retains rich
runs; external clipboard data is currently plain text, not HTML/RTF.

Tests in text_tests.rs and canvas_text.rs cover range/grapheme operations, mixed
layout, native fonts/fallback, clipboard/history, real widgets/focus, preview
transactions and rotated eight-handle resizing at 50–400%. Existing text_controller
and mixed object regression suites remain active. Shape text and sticky notes
reuse these primitives; connector/formula label hosts and PDF serialization
remain future work. See ARCHITECTURE.md and TEST_PLAN.md for platform/manual limits.

For text-only selections, the contextual −/+ buttons scale `TextContent.style.size`
and every `FormatRun.style.size` by reciprocal 0.9/1.1 factors. They do not change
`Placement.scale`, object identity or other character/paragraph properties, and
each action is one journal operation. Other selections keep geometric scaling.
Mixed-size Text controls display an explicit `Mixed` entry without a representative
font-size slider; entering a valid numeric size is an explicit uniform-size edit.
Opening or switching formatting menus is read-only and does not add history.

### M1.9 shape text host

`Shape.text: Option<ShapeText>` stores rich content and vertical alignment on the
canonical Shape snapshot. It retains the shape's ID, placement, styling, and
connector relationships; there is no canonical child TextObject. `canvas_text.rs`
creates a transient TextObject adapter with that same ID while the shared
TextSession is active. The existing editor, range formatting, font previews,
clipboard, and undo journal therefore serve both standalone text and shapes.
Shape content updates route through `Drawing::replace_text_adapters`, which
replaces only embedded content and keeps shape geometry/style intact.

Supported closed shapes derive a conservative text region from local geometry.
The renderer uses the shared cached rich-text layout, applies paragraph
alignment, shape vertical alignment, and shape rotation, and clips to the text
region. A small overflow marker leaves the full editable content untouched.
Reflection relocates the region while rendered glyphs remain readable. Editing
uses the existing unrotated text overlay. Connectors continue to reference the
unchanged canonical shape ID. Text inside shapes is memory-only, like the rest
of current drawing content; no PDF persistence is introduced.

### M1.10 sticky notes

Sticky notes use `sticky_note: Some(StickyNoteOptions)` on the canonical Shape,
rounded-rectangle geometry, ShapeStyle fill, and shared ShapeText content. They
reuse the existing shape renderer, eight local resize grips, selection,
transforms, clipboard, history, and connector relationships. The top Sticky
Note tool creates a default 220×180 object at the pointer and enters the shared
Shape text session. `DrawingPreferences.sticky_note_color` affects new notes
only. The separate Note appearance menu patches background/shadow/auto-height;
Text | Paragraph retains the shared rich-text controls. Auto-height expands to
measured content, and Page-constrained growth keeps the text while showing the
overflow marker. Notes remain in-memory pending PDF persistence.

## M1.11 organization source map

`group.rs` adds the actual Group CanvasObject and bounded forest validation;
`group_commands.rs` is a private child module of Drawing, implementing ownership,
scoped selection targets, grouping/ungrouping, inherited locks, Arrange and
postorder normalization. It shares Drawing's canonical ObjectSnapshot vector and
Replace journal. Bounds/parent indexes are derived; child lists and individual
lock flags are semantic. Children keep world-space placements and stable IDs.

Selection caches expanded descendants by revision/membership. Frozen DragSession
captures those IDs and sources once; all preview/commit routes expand without
duplicating transforms. Canvas's normal sequence supplies both visible stacking
and highest-index geometry picking. Group edit scope is session-only. Clipboard
capture includes all descendants; validation checks the entire ownership forest,
and paste remaps group members and internal connector targets to fresh IDs.
Uncopied attachment targets detach. New pasted roots join the active scope.

`group_tests.rs`, included by canvas_selection, covers both layouts, hierarchy and
nested regrouping, identity/history, move/scale/rotate/flips, rich text/sticky/ink
preservation, internal/external connectors, clipboard remapping/validation, lock
inheritance/unlocking, all Arrange commands, geometry picking, area scope, actual
keyboard/double-click/text editing and frozen offscreen drags at 50–400% zoom.
See ARCHITECTURE and UI_DESIGN's M1.11 sections for interaction and lock policies.
PDF storage remains blank-only; organization does not add persistence or snapping.

Single-selection shape handles now resolve their one ID through Drawing's index,
including when the selected object is a Group; they do not scan the document on
every hover/paint. Movement benchmarks explicitly capture their frozen move because
dense magnetic-port fixtures otherwise measure connector gestures accidentally.

## M1.12 snapping source map

- `snapping.rs`: portable settings/sensitivity, target feature cache, axis latches,
  equal-spacing neighbors, resize projection/reconciliation and pure align/distribute
  planning. `snapping_tests.rs` covers geometry, thresholds, hysteresis, grid,
  constraints, far coordinates and a release candidate-query benchmark.
- `canvas_snapping.rs`: candidate capture and paint-only alignment/spacing overlays
  on the existing Canvas. `canvas_selection.rs` applies corrections to original
  DragSession proposals and local shape grips; `canvas_text.rs` uses the same
  cache with the existing measured text-resize session. No second drag engine.
- `alignment_commands.rs`: Drawing's scoped eligible/reference bounds and atomic
  per-root translations with reverse-index connector updates and the shared journal.
- `ui/snapping_controls.rs`: shared session/default controls. Settings schema 7
  migrates old preferences; toolbar Snap is compact or placed inside View. Grid
  drawing in `editor.rs` uses the same document origin/spacing on Pages/Whiteboards.
- `alignment_tests.rs`: actual controller samples across zoom/pan, gesture undo,
  locked refs, nested scope, rich text resizing, rotated grips, group/external
  connectors, six alignments and two distributions. Legacy exact-drag fixtures
  explicitly disable object snapping; separate regressions exercise it enabled.

Group alignment bounds union non-connector descendants; target wires still use
stable target IDs and affected routes update in one transaction. Direct wire
movement and clipboard retain their separate existing detach/remap policies.
Settings defaults and active-tab snapping controls never save canvas content;
PDF persistence remains the M2 gate. See ARCHITECTURE/UI_DESIGN for policies.

## M1.13 formula source map

- `formula.rs`: standalone semantic FormulaObject with stable identity, owner/surface,
  placement, exact UTF-8 LaTeX source, color and derived layout/baseline. Bounds feed
  normal selection, grouping, transforms, locks, alignment and clipboard.
- `formula_render.rs`: bounded LaTeX-Rust parsing/layout and conversion of its egui
  0.36 vector output to the application egui 0.37 shapes. STIX Two Math is initialized
  once. This source is authoritative; vector shapes are derived and never serialized.
- `canvas_formula.rs`: tool creation, double-click source editing, per-object preview
  cache, contextual color/scale controls and Escape/commit behavior. Preview drafts
  are UI state; one committed creation/edit is one Drawing journal command.
- `formula_tests.rs`: model identity, undo, clipboard, grouping, lock, ownership and
  source validation coverage. Renderer fixtures cover fractions, roots, scripts,
  sums, integrals, limits, matrices, cases, aligned equations and invalid input.

Supported math syntax is the renderer's math-mode subset; arbitrary packages, text
documents, scripts and TikZ are not supported. Source is limited to 16 KiB and 128
tokens, with parser depth 32. Rendering is synchronous but input-size/depth bounded;
UI caches retain the previous valid preview during invalid edits. Editable PDF storage
remains M2 work; this milestone adds no saved formula payload.

### M1.13 typography/configuration enhancement

`latex_config.rs` owns global defaults/document additions, bounded custom commands
and math-only inheritance. `formula_render.rs` now emits Latin Modern Math SVG with ink/baseline
metrics and paints cached, antialiased resvg textures at physical pixel density;
the old egui 0.36 conversion and duplicate dependency are removed. `canvas_formula.rs`
keeps formula source editing and per-object layout/texture caches. Defaults size/color
are captured at creation; zoom/resize/DPI determine only display resolution.

`ui/latex_controls.rs` supplies global Apply/Reset and document Validate/Apply draft
editors. `settings.rs` persists global defaults through existing Preferences.
`document.rs` adds optional serde LaTeX fields; `drawing.rs` journals settings,
effective global snapshots and formula/group bounds together. `app.rs` preflights
all tabs on global change, updates current document metadata, and retains existing
memory-only protections. `pdf.rs` rejects nondefault LaTeX document configuration;
no PDF schema/graphics persistence is implemented. Configuration documentation:
[LATEX_CONFIGURATION.md](LATEX_CONFIGURATION.md).

The current font is `assets/fonts/latinmodern-math.otf` (Latin Modern Math),
loaded through `MathFont::from_bytes`. Source, layout, object and texture interfaces
stay the same. Old STIX and Computer Modern preference identifiers migrate to
`latin-modern-math`; unknown presets resolve to the same bundled Latin Modern face.


`latex_config::inspect` reuses the configuration definition parser and
validation to build a read-only configuration view. `canvas_formula.rs` caches
this view per session configuration and refreshes from the owning Drawing
global/document snapshots, preserving source/cursor and invalidating previews
only on configuration changes. Settings navigation uses existing dialogs; no new
canonical state or persistence format is introduced.

## M1.14 image source map

- `image_object.rs`: immutable ImageAsset content IDs/original bytes, bounded
  PNG/JPEG/WebP decoding with orientation, ImageObject geometry/selection/resize.
- `image_import.rs`: native worker and browser picker/drop/clipboard adapters,
  captured destinations, bounded reads, lossless PNG encoding of screenshot pixels.
- `canvas_images.rs`: completed-import insertion/replacement, texture caching,
  image formatting and local resize-handle helpers in the existing canvas controller.
  The image mesh, oriented outline and eight resize handles derive from the
  same effective image. The shared rotation ring uses the image's oriented bounds. A move or rotation composes the shared
  selection placement with the committed image. An intrinsic resize supplies its
  preview snapshot directly. Mixed selections and groups use the shared overlay.
  Overlay geometry is generated from the current gesture each frame. Contextual
  controls follow the image bounds and are disabled during resize. During moves
  and rotations they return at the committed bounds after the gesture.
  Escape during an image transform discards the preview and leaves the selected
  image or group outlined at its original position.
- `object.rs`, `drawing.rs`: Image snapshot dispatch and weak asset interning;
  canonical object/history handles retain assets. Generic transforms/grouping and
  existing journal operations remain shared. ImageResize uses the same DragSession
  ownership/revision/view guards alongside existing local shape/text resize adapters.
  Image resize uses free local dimensions and derives Shift-constrained proportions
  from the captured image. Modifier events reuse the last sampled document point,
  including after pointer hover loss, and refresh snapping against the new constraint.
- `object_clipboard.rs`: version-2 image asset table/reference interchange, with
  version-1 compatibility for earlier content. Object IDs remap; asset content IDs
  remain stable. Image originals are shared independently of GPU texture lifetime.
- `image_controller_tests.rs`: imports, screenshot/drop events, source replacement,
  clipboard/history/assets, groups, opacity, selection, zoom/offscreen movement,
  eight-handle resizing, texture reuse and an explicit release movement benchmark.

Image tools never read workspace paths implicitly. Source files can be deleted
following import. Image objects and assets remain unsaved session content until
M2's single-PDF visible-image/edit-payload round-trip gate.

## M1.14 embedded file attachments (#53)

- `asset.rs` holds bounded SHA-256 original-byte resources. `drawing.rs` interns
  resources for both image and attachment snapshots. The typed image wrapper and
  texture cache retain image-specific information.
- `attachment.rs` holds card metadata and geometry. `canvas_attachments.rs`
  handles insertion, replacement, rendering and attachment menu commands.
  `canvas_selection.rs` uses the existing oriented frame, snapping, hit testing
  and history.
- `attachment_io.rs` coordinates picker/drop reads, browser downloads, native
  no-clobber exports and platform application association dispatch.
- `object_clipboard.rs` supports v3 mixed asset references plus prior clipboard
  versions. Strong snapshot references retain resources through undo/redo.

## Scientific Code Listings (#64)

- `code_listing.rs` defines presets, source validation, range normalization
  and the portable listings configuration subset.
- `canvas_listings.rs` owns the unified dialog, layout and watch scheduling.
  `attachment_io.rs` reads native links on background workers.
- `LatexPreferences` stores custom presets and the import default.
- `object_clipboard.rs` carries authored listing state and embeds shared
  source bytes once. Path metadata alone does not grant filesystem access.

## Scientific coordinate systems (#63)

- `coordinate.rs` defines the five presets, authored configuration, validation,
  and CanvasObject implementation.
- `coordinate_expression.rs` parses and evaluates the bounded numeric grammar.
  `coordinate_geometry.rs` samples, clips, caches, and projects logical curves
  and surface wires. It also generates axes, grids, ticks and markers.
- `coordinate_tikz.rs` generates and parses the bounded, editable TikZ subset;
  source text is stored with each coordinate object.
- `canvas_coordinates.rs` handles placement, the transactional modal, and the
  vector renderer shared with preview.
- `object.rs`, `drawing.rs`, `canvas_selection.rs` and `object_clipboard.rs`
  integrate coordinate systems with the common document and interaction paths.

## Integrated desktop header and dialog host

`app.rs` places the shared tabs and toolbar above the Explorer and canvas.
`ui/chrome.rs` provides the Linux window controls and the application menu.
`ui/tabs.rs` fits fixed-height tabs, exposes overflow, and reports reorder
insertions. `app.rs` applies reorder actions to the existing editors and
positions the three toolbar groups; `ui/toolbar.rs` renders their controls.
`ui/dialog.rs` presents configuration content in an immediate native viewport
or an embedded modal. Dialog drafts, validation and document transactions
remain with their original settings or canvas components. Settings offers System
alongside explicit Light and Dark. Native file pickers continue to use rfd.

## Ink chunk joins and Whiteboard paint candidates

`canvas.rs` derives a pressure-bearing centerline and asks `ink_mesh.rs` to
tessellate opaque tangent strips, cap the real stroke ends, and carry the
incoming tangent at each chunk boundary. Translucent coverage is still unioned
in `ink_tiles.rs`. Whiteboard candidate selection reuses the bounds hierarchy
in `eraser_index.rs`. Shape and ink caches retain their tessellation at the
current scale and DPI across camera translation.

For highlighter performance, `Cached::paint` in `canvas.rs` chooses between
live tiles and the bounded complete mesh for compact completed strokes.
`ink_mesh.rs` unions marker sections per stroke. `ink_tiles.rs` trims
unreferenced vertices after clipping. The release profiling fixture is in
`src/highlighter_benchmark.rs`.

## Freya migration milestone 1

The separate Freya workspace shell and its desktop launch instructions are described in [Freya workspace](FREYA_WORKSPACE.md).
