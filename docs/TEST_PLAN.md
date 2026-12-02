# Tests and CI release gates

The general lists include planned acceptance tests, not a statement that all
features exist. Milestone result sections are historical observations; later
results supersede earlier counts/scope. See [CODEBASE_GUIDE.md](CODEBASE_GUIDE.md)
for current tests/CI and [DEVELOPMENT_LOG.md](DEVELOPMENT_LOG.md) for attribution.
Ink PDF round trips, multipage creation and browser directory handles remain future gates.

## Always
- cargo fmt --all -- --check
- cargo clippy --all-targets -- -D warnings
- cargo test --all-targets
- cargo check --target wasm32-unknown-unknown
- trunk build --release
- Native cargo check/build on Linux, Windows, macOS via CI.

## Document correctness
- A4 page size and 1, 2, and multiple pages.
- Empty PDF / corrupted PDF / absent native payload / unsupported newer schema.
- Round-trip ink points, stroke IDs, modes, camera, page bounds, negative coordinates.
- Independent PDF parser can parse outputs; manually open sample in common reader and inspect appearance.
- Export/reopen 10 times; one attached current JSON payload; no hidden sidecars.
- Simulated interrupted save preserves original file (desktop); browser shows actual save state.

## Explorer and UI
- Renaming folders preserves path consistency, no traversal out of root.
- Opening/saving notes nested in real workspace.
- Resizing left sidebar, switching tabs, zoom gestures; undo/redo.
- Browser with directory API: permissions prompted and writes verified.
- Browser without API: import/download explicitly; do not report disk save.

## Milestone checklist
Each PR must show checks executed and manual observations. Only mark a milestone complete once the relevant tests pass in desktop and web build.

## M0 shell smoke check (current UI includes M0.5)
- Native: `cargo run --locked`; browser: `trunk serve`, open the localhost URL.
- Resize Explorer by dragging its divider; shrink and expand the window.
- Create/open one document of each type and switch tabs using keyboard focus.
  Do not change a document's type: the old M0 preview toggle was removed in M0.5.
- Follow the detailed M0.5 workflow below for creation, persistence and navigation.
- Inspect browser console for startup errors. A WebGL2-disabled startup should
  show an error instead of leaving the loading message indefinitely.
- CI compile checks do not substitute for native/browser visual smoke tests.

## GitHub Pages deployment follow-up (M0)
- Run `trunk serve --open`: the app loads at the local root; resizing retains a
  full-window canvas, and both preview modes still work.
- Run `trunk build --release --public-url /XiToc/`: inspect `dist/index.html`
  and confirm generated JavaScript/WASM URLs start with `/XiToc/`.
- Serve `dist/` mounted at `/XiToc/`; request the HTML, JavaScript and WASM and
  confirm successful responses. In a WebGL2 browser, confirm startup, resize
  and A4/Whiteboard switching, with no failed asset requests.
- Set Pages source to GitHub Actions. Push to `main` or dispatch the GitHub Pages
  workflow on `main`; verify build, artifact upload and deploy succeed, then
  open `https://fredericwaldmann.github.io/XiToc/` and repeat the browser checks.
- CI remains responsible for native builds; Pages deployment uses `pages.yml`
  only. Manual dispatch on another branch must not deploy.

## Desktop release pipeline (M0 distribution follow-up)
- Run `python3 -m unittest discover -s scripts -p 'test_*.py'`. These test archive
  contents, missing/empty output, CPU mismatches, unexpected paths, corrupt ZIPs,
  executable permissions, manifest/tag mismatch and Cargo binary-name discovery.
  Format-header fixtures are not substitutes for compiling or launching apps.
- Validate `.github/workflows/release.yml` with actionlint. Run the usual fmt,
  Rust tests, Clippy, native build, WASM check and Trunk build.
- Build Linux with the explicit release target and run `scripts/release.py package`;
  inspect the tar contents, bytes, CPU format and execute permissions.
- On GitHub: push a new version-matching `v*` tag containing the workflow/scripts.
  Confirm all four native jobs pass before publish starts, the release notes are
  generated, and all four correctly named archives are attached.
- Introduce a failed build in a test version: publication must be skipped. A
  mismatched tag/version must fail in prepare before native builds start.
- Interrupt an asset upload: any release created must remain a draft. Inspect
  and remove an incomplete draft before retrying. An existing published release
  must not be overwritten. Manual dispatch must check out the specified tag.
- Download/extract each real archive, launch on the matching OS/CPU, resize the
  window and switch preview modes. Check unsigned Windows/macOS warnings and
  Linux runtime requirements as documented in README.md.
- These remote failure scenarios and Windows/macOS runtime checks require GitHub
  Actions/desktop machines; local archive fixture tests do not prove them. 4f1710cb3ec1ae9b8aeea959ea04b6c79c16731c

## M0.5 document identity and creation
Automated coverage includes kind/UUID/settings classification, one-file blank PDF
round trips, independent writer/reader interoperability, ordinary PDF Page/read-only
fallback, corrupt/future payload rejection, real workspace creation/restart/reopen,
external relocation with open-tab path reconciliation, filename collision and failed-write preservation, symlink and
path traversal rejection (including a swapped directory after validation), both
headless editor layouts, and navigation without document conversion.

Manual native check:
1. Open a small real workspace with nested folders. Verify Pages/Whiteboards are
   virtual sections with the same real folder hierarchy; no category folders appear.
2. Select a nested folder; New Document → New Page Note → enter a filename. Repeat
   using a folder's context menu → New Whiteboard. There must be one `.pdf` per
   document, no sidecars, and each file appears in exactly one category.
3. Page Note scrolls through an A4 page boundary. Whiteboard has no page boundary;
   drag or space-drag pans, Ctrl/Cmd-wheel/pinch and +/− zoom; Reset view recenters.
   No editor control changes the document kind. Close/reopen each tab.
4. Restart XiToc, reselect the workspace, reopen both PDFs. IDs and types must be
   preserved. Move/rename a PDF using the OS file manager, Refresh and reopen at
   its new path; type and identity remain unchanged. Full mutation UI is M3.
5. Open the PDFs in an ordinary PDF viewer. Each displays a blank A4 page. Inspect
   the embedded `XiToc/document.json` attachment. A Whiteboard's finite PDF page is
   a fallback only. Poppler checks can be repeated with:

   ```sh
   XITOC_PDF_REVIEW_DIR=/tmp/xitoc-blank-pdfs cargo test blank_types_round_trip
   pdfinfo '/tmp/xitoc-blank-pdfs/Page Note.pdf'
   pdfinfo /tmp/xitoc-blank-pdfs/Whiteboard.pdf
   pdfdetach -list /tmp/xitoc-blank-pdfs/Whiteboard.pdf
   pdftoppm -singlefile -scale-to 500 -png /tmp/xitoc-blank-pdfs/Whiteboard.pdf /tmp/xitoc-whiteboard
   ```
6. Attempt a duplicate filename and an unwritable folder. Show the error; preserve
   existing bytes and keep the dialog open for correction. Open a corrupt PDF and
   an ordinary third-party PDF: errors/read-only state must never overwrite them.

Manual web check (`trunk serve`, WebGL2 browser):
1. No real workspace is implied. Create both types with explicit filenames and
   confirm the requested browser PDF downloads, or retry with Export PDF.
2. Close/reopen from the session tree. Reload the browser: session state resets;
   explicitly import each exported PDF, confirm original type/layout returns.
3. Import an ordinary PDF: read-only Page classification, no fake blank content.
   Export preserves its original bytes. Duplicate import names are rejected.
4. Cancel file selection/download, block downloads, and deny permissions. Never
   show a verified permanent-save status. No backend or directory API is involved.

M0.5 does not implement content editing, existing-PDF updates, saved camera changes,
auto-restoring workspace handles, background scans, filesystem mutation controls,
or browser directory handles. Those stay in their later milestones.

## M0.6 UI foundation

Automated regression coverage includes metadata-derived page/board rendering,
transient view controls preserving document data, pointer activation of tab filenames,
and application layout at
narrow/wide logical sizes with both themes and display scaling.

Manual (desktop and WebGL2 browser):
1. Open/create Page and Whiteboard PDFs using the M0.5 flows above. Capture an
   Explorer-visible screenshot, a Page screenshot and a Whiteboard screenshot.
   Check neutral paper workspace, centered A4 edge/shadow and borderless dots.
2. Open several long filenames. Switch by tab and Explorer, close active/inactive
   tabs, reopen from Explorer. Types stay fixed; closing does not delete anything.
3. Expand/collapse category and folder chevrons; select a nested creation folder;
   use New/context menus. Drag the Explorer divider, hide/show Explorer.
4. Resize from 1100×800 through 800×600 to 480×640. Check scrolling tabs, toolbar
   overflow menus, file truncation, status details and the creation dialog. At
   narrow sizes hide Explorer for more workspace. No overlapping controls.
5. Switch Light/Dark; repeat at 150% and 200% scaling. White paper remains white,
   labels readable, focus/hover/selection distinct. Use Tab/Enter/Space to reach
   tabs, close buttons, sidebar toggle, menus and zoom; inspect focus outlines.
6. Disabled tools never edit content. Whiteboard +/−, Reset and grid toggle work;
   pan/zoom still works. Reopen restores PDF metadata, not transient navigation.
7. Import an external PDF: read-only explanation, no fake blank preview. Export
   cancellation never claims a permanent save; long messages remain accessible.

Browser screenshots verify actual rendering, not native platform startup. Native
OS dialogs, high-DPI displays and Windows/macOS runtime still require matching
machines; record precisely which checks were executed in each PR.

## M1 drawing engine

Automated gates: vector stroke identity/style/pressure/serde readiness; page and
document ownership validation; transform round trips under zoom/pan/resize/DPI and
large coordinates; swept eraser segment/dot hits; add/erase command undo/redo,
stacking order and redo-branch truncation; document isolation. Actual ordered egui
pointer events exercise both layouts, taps, erasing, keyboard shortcuts and A4
margin excursions. Dirty-tab Escape, external replacement/deletion refresh and
native close cancellation protect in-memory ink. Navigation ignores pre-press
motion and layout retries; settings remain open during adjustments. Existing PDF/storage/UI tests
must continue passing; no M1 test should claim PDF ink persistence.

Manual browser/native:
1. Create a Page Note. Draw curves, fast diagonals and dots using Pen. Change Ink
   color/width. Check rounded caps/joins and continuous input. Draw across each
   paper edge and back: no ink outside the page or bridge across the margin.
2. Zoom in/out (View +/−, Ctrl/Cmd-wheel/pinch), scroll, resize and change UI scale.
   Ink stays attached to paper. Select Hand/Space-drag to scroll without drawing.
3. Erase a stroke and sweep across several; ring matches the eraser radius. Undo
   restores the full gesture and original order; redo erases again. Undo several
   pen strokes, redo, then draw after undo: the abandoned redo branch disappears.
4. Create a Whiteboard and repeat drawing, erasing and undo. Hand, Space-drag and
   middle-drag pan; zoom preserves world attachment. Switch tabs/Explorer: each
   document retains independent ink, camera, style and history.
5. Verify dirty dots/status, disabled dirty-PDF export and truthful Ctrl/Cmd+S.
   Close a dirty tab: Keep editing/Escape retains it; explicit Discard closes it.
   Reopen from Explorer: only the original blank PDF returns. Dirty native quit
   and workspace replacement also warn. Canceling a folder picker preserves work.
6. Externally replace/move/delete a source PDF, then Refresh: unsaved ink is never
   overwritten or dropped. Missing-source tabs stay open until explicit discard.
7. Browser reload/leave should request its standard warning after drawing. Prompt
   availability depends on browser/user activation; forced termination cannot be
   prevented. No crash recovery or ink persistence is claimed.
8. External PDFs stay read-only, with preview unavailable; no drawing or rewrite.
   Check narrow toolbar menus, both themes and high-DPI hardware where available.

Capture actual Page/Whiteboard drawings and the discard dialog, and record the
browser/native environments used. Physical stylus pressure, prolonged handwriting
performance, OS dialog interaction and Windows/macOS startup require real devices.

## M1.1 eraser performance (#14)

Automated: compare indexed erasing with the original smoothed-path full scan
for 1, 100 and 10,000 strokes (dots and curves, varying widths), both document
types and 0.1×/1×/8× zoom. Verify complete gesture undo/redo, original stacking
order and index invalidation after history changes. A deterministic sparse-query
test verifies only one candidate out of 10,000, surface isolation and inclusive
width tangency at coordinates near 1e12. A diagonal sweep through a 100×100
stroke grid selects the 100 diagonal candidates rather than all 10,000. Existing ordered pointer-event and
keyboard undo/redo tests still cover the real controller.

Run `cargo test --release eraser_performance -- --ignored --nocapture` for timings.
The test uses 100-point strokes, reports the original full-scan hot path versus
indexed sampling for 200 pointer samples, index construction separately, and a
long sweep plus commit. These are CPU sampling timings, not end-to-end frame
latency or universal performance thresholds. Regular CI uses correctness/work
counts rather than flaky wall-clock limits.

Manual native and WebGL2 browser:
1. Create a Page Note and a Whiteboard, draw small and dense sets of strokes.
2. Select Eraser; move through empty areas, repeatedly over already erased ink,
   and sweep quickly across several strokes. Check the ring stays responsive
   and only intersected whole strokes disappear, including dots and thick ink.
3. Repeat zoomed out/in using Ctrl/Cmd-wheel or View controls and after panning;
   check ring/hit alignment. Undo once restores the complete sweep in original
   order; redo erases it again. Draw after undo to exercise branch truncation.
4. Switch tabs and repeat; check isolation and drawing after erasing.

Ink remains memory-only until M2; these tests do not imply PDF ink persistence.

Local release-mode reference results (Linux, synthetic CPU-only workload; timings
vary with host load):

| Workload | 100 strokes | 10,000 strokes |
| --- | ---: | ---: |
| Original scan, 200 empty-space samples | 245.7 ms | 43,127.7 ms |
| Index construction | 0.115 ms | 14.607 ms |
| Indexed, 200 warm empty-space samples | 0.017 ms | 0.017 ms |
| Original half erase + undo (selection excluded) | 0.005 ms | 10.038 ms |
| Batched half erase + undo (selection included) | 0.012 ms | 8.741 ms |
| Indexed long diagonal sweep + commit, including rebuild | 0.115 ms | 40.312 ms |

The diagonal sweep covers 20,000 document points on each axis. The original
algorithm is retained as a test-only oracle so the same fixture can compare it
with the indexed implementation. These sampling measurements exclude rendering.
The hierarchy's segment clipping reduced the 10,000-stroke diagonal case from
527.6 ms in the initial rectangle-only implementation to 40.3 ms in the final
run (host load varies). Interactive native/browser smoke tests were not performed
in this run; follow the manual procedure above on actual devices.

## M1.1 Settings (#6)

Automated: open via Edit → Settings, change theme and Explorer visibility, close
with Done and Escape; serialize/save/recreate the app with every implemented
preference; apply drawing defaults to both document types without changing
existing ink or PDF metadata; test middle-button pan enabled/disabled using real
pointer events. Validate ranges/opacity, malformed and future JSON, missing-field
defaults, and preservation of unsupported settings on automatic save.

Manual native and browser:
1. Open Edit → Settings without opening a note. Visit all four sections using
   pointer and Tab/Enter. Change theme and Show Explorer; close using Done and
   Escape, reopen. Check narrow windows, both themes and 150%/200% UI scaling.
2. Set default color, width and eraser radius, then create/open a Page Note and
   Whiteboard. Draw and erase; the default style/radius should be used. Change
   defaults again: newly opened tabs inherit them, existing ink is preserved.
3. Toggle middle-button pan off/on in an existing Whiteboard; verify navigation
   changes immediately. Hand/Space-drag and Ctrl/Cmd-wheel zoom still work.
4. Close/restart native XiToc or reload/reopen the browser at the same origin.
   All preferences should survive; notes and workspace handles are not restored.
   Browser note ink remains memory-only until M2.
5. Block browser localStorage or fill its quota: check the Settings warning and
   session behavior. Clearing site data resets defaults. Native disk errors are
   logged by eframe. Inspect the OS app.ron / localStorage preference key to
   confirm that it contains no document content or workspace paths.
6. Stroke Smoothing (#12) and eraser modes (#13) are enabled; pressure controls are documented in the #15 section below.

Local validation for this change: fmt, Clippy with warnings denied, 42 tests
passed (the existing eraser benchmark is ignored), native build, WASM check and
Trunk release build. Firefox headless/WebGL2 smoke verified opening the actual
modal, all four sections, theme/Explorer live changes, Drawing width adjustment,
Input Devices, and localStorage restoration after reload. Native platform restart
and Windows/macOS runtime checks remain manual; app reconstruction/storage-hook
round trips are covered automatically.

## M1.1 stroke smoothing (#12)

Automated gates cover raw 0% geometry, dots/two-point strokes, 25/50/75/100%
strengths, monotonically reduced jitter (including improvement over the original
M1 curve at the default), exact endpoints and 90-degree corners/tiny hooks,
convex bounds, far-origin precision and zoom/pan/resize transforms. Every prefix
of a 1,000-sample stream must match the final reconstruction, rewrite only bounded
trailing geometry, and perform no work for unchanged input. A 1,200-sample actual
controller test verifies stable mesh reuse during drawing/idle/release. Both
surfaces at 0.1×/1×/8× verify capture at pointer-down, preview/release equality,
raw JSON/geometry round trip, settings changes affecting only future strokes,
and undo/redo. Eraser reference comparisons include legacy and adaptive paths.
Preferences tests cover schema-1 migration, every strength and range validation.

Repeat `cargo test --release smoothing_performance -- --ignored --nocapture` for
CPU geometry timings on 100- and 100,000-sample streams. It reports incremental
append processing and a single full reconstruction separately. Timings exclude
input delivery, GPU drawing and display latency. CI uses deterministic bounded
work/cache-identity assertions rather than wall-clock thresholds.

Manual native/WebGL2 browser:
1. Create a Page Note or Whiteboard. Draw the same shallow zigzag, loops/cursive,
   circles, corners, tiny hooks, dots and long continuous line at 0%, 25%, 50%,
   75% and 100% through Edit → Settings → Drawing → Stroke Smoothing.
2. Check that the endpoint follows the pointer, turns stay deliberate, and mouse
   release does not refit the stroke. Compare how jitter changes with strength.
3. Change strength with existing ink present: previous strokes must stay exactly
   as drawn. Repeat after zoom/pan/resize and in another tab/document type.
4. Undo/redo drawing and erasing. Eraser alignment and responsiveness must remain
   consistent with visible strokes. No partial-erasing behavior is added.
5. Reload/restart to verify the preference. Draw again to verify its effect;
   existing note ink is still memory-only until M2 and will not survive restart.

Local validation: formatting, Clippy (`-D warnings`), 50 passing tests (two manual
benchmarks ignored by default), native build, WASM check and Trunk release build.
The release smoothing benchmark passed separately: 100 samples took 0.200 ms
incrementally / 0.080 ms for one rebuild; 100,000 samples took 129.149 ms
incrementally / 49.616 ms for one rebuild (about 1.3 µs per appended sample).
These are local geometry CPU measurements, not GPU/frame/input latency guarantees.

Firefox headless/WebGL2 smoke drew matching shallow zigzags at 50%, 0% and 100%
in one Whiteboard while retaining earlier ink. Visual comparison showed raw
corners at 0% and increasingly rounded small irregularities at higher strengths;
a separate right-angle stroke remained sharp at 100%. Slider interaction and
keyboard undo/redo worked. After discarding the generated scratch ink and
reloading, localStorage/preferences schema 2 retained 100% smoothing. Automated
controller tests cover Page Notes and all five strength/persistence levels.
Physical handwriting latency, native graphical smoke and Windows/macOS runtime
still require matching devices. Local comparison screenshot:
`/tmp/xitoc-smoothing-comparison.png` (not a repository artifact).

## M1.1 stroke and partial erasers (#13)

Automated: analytic capsule disk/strip/end-cap/stationary intersections compared
against independent point-distance samples; middle/end/dot/full/thick cuts;
legacy/adaptive curve survivors preserving every unaffected visible vertex;
repeat/overlap cut merging and tangency without fragment explosion; exact JSON
fragment round trips and pressure interpolation; large origins/long segments.
Controller events cover multiple smoothed strokes in both layouts at 0.25×/1×/4×,
transient previews without document mutation, single-command commit, exact
original/fragment history and stacking, whole-erasing generated polylines and
branch truncation. Tests verify stable/idle preview mesh reuse, rejection of
invalid replacement IDs/style/data, menu mode/size, preference migration and
persistence. Existing #14/#12/PDF/storage/UI tests remain required.

Deterministic performance checks: query only two 16-segment blocks from a
100,000-segment path, preserve original mesh Arcs during partial previews and
reuse cut meshes for repeated identical samples. Run
`cargo test --release partial_ -- --ignored --nocapture` for 100/10,000-stroke
sampling/commit timings and 100/100,000-segment setup/sampling. These CPU timings
exclude GPU rendering/event/display latency; commits and initial fragment meshes
scale with affected vector geometry. Genuine thousands of separated holes can
require thousands of fragments; continuous/repeated cuts must coalesce.

Manual native/WebGL2 browser:
1. Create Page and Whiteboard notes; draw curves, dots, thick strokes and several
   crossing lines at different smoothing strengths.
2. Open the eraser dropdown between Pen and Hand, select Stroke Eraser, sweep
   across several strokes. Whole strokes disappear; one undo restores the sweep.
3. Select Partial Eraser, sweep across the middle and ends of multiple strokes.
   Only intersected sections disappear; visible fragments keep their shape/style.
   Undo once restores all originals in their stacking order; redo restores cuts.
4. Adjust radius in the same dropdown and compare the cursor ring/gap. Repeat
   after zoom/pan/resize and on another tab/type, then erase a survivor again.
5. Reload/restart to verify the selected mode; only preferences persist until M2.
   Current ink remains memory-only; discard only the scratch drawings for reload.
6. Check narrow Tools/document submenus, both themes and keyboard navigation.

Local validation for #13: formatting, Clippy (`-D warnings`), 61 tests passed
(four manual benchmarks ignored by default), native build, WASM check and Trunk
release build. Both partial benchmarks and the existing whole-stroke eraser
benchmark passed separately in release mode.

| Partial CPU workload | Result |
| --- | ---: |
| 100 strokes: 2,000 pointer samples / commit | 10.109 ms / 0.090 ms |
| 10,000 strokes: 2,000 pointer samples / commit | 5.742 ms / 7.846 ms |
| 10,000-stroke document index setup | 9.766 ms |
| 100,000-segment path-block index setup | 2.196 ms |
| 100,000-segment path: 2,000 local samples | 9.133 ms |

Host load affects these measurements; the smaller fixture is not guaranteed
faster in one run. Path-block setup replaced an initial per-segment hierarchy
that took 50.684 ms on the same long-path fixture. The #14 whole-stroke benchmark
still completed 200 warm empty-space samples on 10,000 strokes in 0.006 ms, with
an 8.216 ms document index build. Benchmarks exclude rendering/display latency;
real overlapping content and affected geometry size still matter.

Firefox headless/WebGL2 smoke: created a scratch Whiteboard, drew straight and
smoothed strokes, selected Partial Eraser and swept through all three. Matching
local gaps appeared with preserved survivors and the effective-radius ring.
Keyboard undo/redo restored/reapplied the entire sweep. Stroke Eraser removed
all three originals with one sweep, and undo restored them. The browser
localStorage key contained the selected mode in preferences schema 3. A browser
reload check was interrupted by server recovery; restart persistence is covered
by automated preference round trips. Local screenshot
`/tmp/xitoc-partial-eraser.png` is a session artifact, not a note format or repo file.
Native graphical/physical-device and Windows/macOS runtime checks remain manual;
both layouts and pan/zoom/far-origin behavior have automated controller coverage.

## M1.1 pressure-sensitive input (#15)

Automated: finite/clamped/invalid/absent/zero pressure; old numeric and missing
sample/style JSON; mouse/disabled/0%-strength constant-width fallback; increasing
width and round cap radii; exact local smoothing pressure interpolation and
bounded incremental reconstruction; actual ordered synthetic force/pointer events
on Page and Whiteboard at 0.25×/1×/4×; preview/release/cache equality; local-width
whole/partial erasing, interpolated surviving fragments and exact undo/redo;
randomized tapered clipping versus independent distance samples; settings schema
1–3 migration, range validation, restart persistence and application to new ink.
Existing eraser-index pruning, mesh reuse and smoothing tests remain required.

Manual browser and compatible Windows hardware:
1. Create Page and Whiteboard notes. In Drawing enable pressure, strength 100%,
   minimum 20%. Draw slowly varying light/heavy curves and dots. Check continuous
   rounded thickness, endpoint response, and no release refit. Mouse stays constant.
2. Try 0/50/100% strength, 1/20/100% minimum, enable off/on and smoothing
   0/50/100%. Existing ink must retain its exact appearance. Change settings via
   keyboard and in a narrow dialog with both themes and UI display scaling.
3. Zoom/pan, draw far from origin, erase thin and thick portions with both modes,
   undo/redo and repeat cuts. Eraser ring alignment and responsiveness must hold.
4. Test pen leaving canvas, release outside, contact cancellation, focus loss,
   switching tabs and finger/mouse navigation. Secondary contacts must not supply
   force to the primary stroke. Test browser UI zoom as well as document zoom.
5. Reload/restart only after discarding scratch ink. Preferences must persist;
   note ink remains memory-only until M2. Verify constant-width tablet fallback
   on Linux/macOS and Windows drivers delivering only mouse/legacy touch events.

Physical device pressure/latency and Windows/macOS runtime are unverified here.
Synthetic pressure does not certify hardware, driver support or display latency.

Local validation for #15: fmt, Clippy with warnings denied, 68 tests passed
(four manual benchmarks ignored), native build, WASM check and Trunk release
build. Both existing release partial-erasing benchmarks passed separately:
10,000-stroke index build 8.43 ms, 2,000 partial samples 3.72 ms, commit 8.04 ms;
100,000-segment index setup 3.09 ms, 2,000 local samples 9.03 ms. Host load varies;
these are CPU measurements, not hardware handwriting/display latency guarantees.

Firefox 157 headless/WebGL2 smoke created a scratch Whiteboard, adjusted ink
width, and rendered a synthetic DOM pen stream ramping from 0 to 1 pressure.
Visual inspection confirmed a smooth thin-to-thick curve and round caps; the
queue drained and the unsaved-ink guard activated. Firefox BiDi does not implement
pen pointerMove, so the DOM test temporarily stubbed setPointerCapture for its
synthetic pointer ID; genuine pointer capture and hardware were not exercised.
Drawing pressure sliders changed persisted strength/minimum to 48%/49%; the same
schema-4 localStorage values survived discarding the generated session on reload.
Settings and drawing screenshots are local session artifacts in `/tmp`, not PDFs
or repository fixtures. Automated controller tests cover both document types,
whole/partial erasure/history, secondary-contact isolation and cancellation.
Native Windows/macOS runtime and physical pen testing remain outstanding.

## Archived M1.3 floating drawing workspace (superseded by top toolbar below)

Automated regression exercises the actual floating palette and editor together
in Page/Whiteboard layouts: Pen options appear; Eraser changes the shared
preference/controller mode; adjustments remain open; Escape dismisses on the next
frame; disabled parent UI prevents tool changes; no control click produces ink.
Existing controller, smoothing, pressure, erase/history, mesh cache and spatial
index regression tests stay required. No engine/model/PDF codec changes.

Local validation: fmt, Clippy with warnings denied, 68 tests passed (four manual
benchmarks ignored by default), native build, WASM check and Trunk release build.
Both release partial-erasing benchmarks passed separately. 10,000 strokes:
index setup 8.07 ms, 2,000 local samples 3.65 ms, commit 4.93 ms. 100,000-segment
path: index setup 2.05 ms, 2,000 samples 5.52 ms. Host-dependent CPU measurements
exclude GPU/display/input latency; this UI slice preserves engine caching/indexes.

Performed Firefox 157 / WebGL2 visual smoke with actual release application:
created Page and Whiteboard session PDFs using tab +; dismissed scratch export
dialogs without claiming saved files; inspected white A4 on neutral workspace,
borderless dotted board, palette and both popovers at 1100×760; resized to
480×360 and inspected both themes and scrolling Pen options. Explorer, tabs and
palette occupy separate regions. Drew using mouse pointer events, whole-erased
the stroke and restored it with Ctrl+Z; dirty indicator/export guard followed
history. Screenshots are indexed in `screenshots/README.md`. This verifies the
app against our specification, not pixel parity with Apple's current macOS UI.

Linux native executable was built and launched without startup errors; native
screenshot capture failed (host image tool unavailable for this purpose). Native
interactive drawing, physical pen latency and Windows/macOS runtime remain manual.

To reproduce: run `cargo run --locked`, open a scratch workspace, create both
notes with +, inspect palette/settings and both themes. For browser run
`trunk serve`, open localhost, create both session notes, dismiss export dialogs.
Check small window, popover scrolling/Escape/outside-click, tab switching,
Hand/Space pan, Ctrl/Cmd-wheel/pinch zoom, both erasers and undo/redo. Test Settings
changes against the same smoothing/pressure/mode controls. Ink remains memory-only;
discard only scratch drawings. Proposed future issues/dependencies are recorded
in `CREATIVE_TOOLS.md`; none of their tools are exposed as working controls.

## M1.3 top toolbar, pen types and presets — current acceptance

This supersedes the bottom-floating-toolbar interaction specification. Tools are
in the fixed 40-point panel directly below tabs on both document types.

Automated coverage:
- Preset create/edit/reorder/delete-custom/restore, stable selection/IDs, 32-entry
  limit, name/style/range/unknown-type validation and semantic JSON round trips.
- Preferences 1–4 migrate to schema 5, retaining color/width/smoothing/pressure
  and eraser values; migration produces stable identity. Restart round trips
  retain library order and selection. Invalid/future preferences remain guarded.
- Actual UI clicks create/reorder/delete/restore presets. Toolbar clicks select
  Highlighter in one click without ink on both layouts; creation leaves its editor
  open rather than dismissing itself; disabled controls cannot select tools.
- All three types capture style independently from later preset edits. Synthetic
  force makes Monoline/Highlighter constant-width and Pressure responsive; absent
  force still falls back. Partial fragments keep type/opacity/style, and exact
  undo/redo and JSON round trips hold on Page and Whiteboard.
- Independent triangle-coverage sampling verifies translucent joins/chunk seams
  do not overpaint; idle cached meshes are reused. Existing eraser-index,
  incremental geometry, pressure, zoom, layout and storage/PDF tests remain.

Local checks: fmt, Clippy with warnings denied, 75 tests passed (four manual
benchmarks ignored by default), native build, WASM check and Trunk release build.
Both release partial-erasing benchmarks also passed. 10,000 strokes: index setup
7.46 ms, 2,000 local samples 3.28 ms, commit 4.86 ms. 100,000-segment path: setup
2.64 ms, 2,000 samples 8.16 ms. CPU measurements vary with host load and do not
measure physical pen/GPU/display latency. Existing opaque rendering and spatial
indexes remain intact; translucent strokes reuse the same cached chunk pipeline.

Performed actual Firefox 157/WebGL2 release-app inspection at 1100×760 and
480×360: top toolbar in both layouts/themes, inline color picker, preset settings,
custom creation/rename/reorder and scrolling management controls. New-preset
popover self-dismissal and narrow strip clipping were caught and fixed, then
rechecked. Created Monoline ink and drew a translucent Highlighter over it; the
underlying ink stays readable. Verified custom name/order/selected UUID in the
actual localStorage state before and after browser reload; all survived. Only
scratch session ink was discarded. Screenshots: `screenshots/README.md`.
Linux native executable launched without startup errors. Physical pressure and
interactive native Windows/macOS behavior remain unverified.

Manual reproduction:
1. Run `cargo run --locked`, select a scratch real workspace and create both types.
   Or run `trunk serve`, open localhost and create browser session notes. Dismiss
   scratch export dialogs; ink cannot be saved to PDF until M2.
2. Select Black/Blue/Red, Highlighter and Pressure pen. Inspect color/thickness
   previews and selection. Draw, smooth, pan/zoom, erase in both modes, undo/redo.
3. Use preset +; its editor opens. Rename, change type/color/width/opacity/smoothing
   and pressure options. Create multiple custom presets, reorder, delete custom
   entries and restore defaults. Default presets may be edited/reordered but not
   deleted. Confirm Settings → Drawing uses the same values.
4. Resize to 480×360, scroll preset strip with trackpad/Shift-wheel or Tab through
   buttons, open/scroll popovers, dismiss by Escape/outside click. Check light/dark
   and confirm no bottom toolbar or overlap with Explorer/tabs.
5. Restart/reload only after discarding scratch ink; presets survive independently
   of document bytes. Repeat on compatible physical stylus hardware for pressure.

## M1.4 selection implementation gates

Test shared identity/bounds/placement and backward semantic decoding; click/multi/
full-envelope lasso (concave, crossing, degenerate, pressure and thick ink); uniform
move/resize, cancel and one-command commit; copy/duplicate/paste/delete with fresh
IDs, preserved properties/order and exact undo/redo. Test scope/page bounds, zoom,
DPI and far-origin coordinates; transformed whole/partial erasing; focus/shortcut/
context-control isolation; clipboard payload validation and cross-tab fallback.
Run all existing fmt/Clippy/test/native/WASM/Trunk gates and retain cache/index
performance checks. Actual native/browser observations must be recorded separately
from compilation, including narrow windows, both themes and document types.


### M1.4 performed verification

Formatting, Clippy with warnings denied, all-target tests (95 passed, five ignored
manual benchmarks), native build, wasm32 check and Trunk release build passed.
All five ignored release benchmarks also passed, including indexed lasso with a
4,000-edge region around a 100,000-point path (27.28 ms containment on this host).
Cached mesh reuse during preview and indexed erasing remain covered. These CPU
measurements do not measure physical stylus/display latency or establish a
cross-device performance guarantee.

Actual Firefox 157/WebGL2 release app was exercised at 1100×760 and 480×360:
click/multiple selection, live lasso, move preview, corner resize, duplicate,
copy between Whiteboard and Page, Edit-menu paste, delete/undo/redo, context
controls and light/dark appearance. Browser inspection caught unsupported web
RequestPaste dispatch; web menu Paste now uses the session bundle immediately,
while standard DOM paste events can supply system payloads. Captures are linked
in `screenshots/README.md`. Linux native startup passed; interactive native
selection/system clipboard, Windows/macOS and physical pen remain manual.

Manual reproduction:
1. Run `cargo run --locked` or `trunk serve`; create scratch Page and Whiteboard
   documents. Draw with multiple presets; ink remains memory-only until M2.
2. Choose Selection, click ink, Shift-click to toggle others, click empty canvas
   to clear. Choose Lasso, enclose complete strokes, release; Selection returns
   with a group box. Touching or crossing the lasso boundary excludes a stroke.
3. Drag selected ink; drag a corner to scale proportionally. Repeat after zoom
   and pan, and on page edges. Escape cancels a drag. Undo/redo each gesture.
4. Use Ctrl/Cmd+A/C/V/D, Delete and Ctrl/Cmd+Z/Shift+Z, then equivalent Edit and
   context menus. Copy into another document; check fresh IDs through tests.
   Edit text in a preset popover and confirm canvas shortcuts do not steal input.
5. Erase transformed ink with both erasers; undo. Resize the window to 480×360,
   check both themes and confirm contextual controls stay inside the editor.

Intentional limits: page-local selection, proportional scaling only, conservative
rounded highlighter envelope, 4,096 lasso vertices (overcomplex gestures cancel),
and clipboard caps of 512 objects / 200,000 input points / 4 MiB. No PDF ink saving,
future object creation, nonuniform scaling or rotation is implemented.

## Unified canvas object architecture follow-up

Automated gates cover unique object creation and duplicate rejection, lookup and
missing IDs, object type/ownership, ordered traversal, undoable stacking in both
directions and redo branching, rotated AABBs/anchors/hits, inverse/composed
transforms, raw style/sample preservation, pressure/dot hits and legacy placement
JSON. Controller regression exercises both erasers on scaled and rotated ink in
Page and Whiteboard with exact undo/redo; existing input/presets/smoothing/cache/
index tests remain required. Rotation is a domain API, with no new UI control.

Manual verification: run `cargo run --locked` or `trunk serve`, create scratch
Page and Whiteboard notes, draw with every preset and varying supported pressure,
select/move/resize, erase using both modes, undo/redo, pan with Space and zoom
with Ctrl/Cmd-wheel. Check existing clipboard/duplicate/delete and overlapping
stroke selection. No new toolbar controls should appear; ink remains memory-only.
Physical pen, native Windows/macOS and interactive browser behavior require
separate runtime verification; compilation and headless UI tests do not certify them.

Performed for this follow-up: formatting, Clippy with warnings denied, 98 tests
passed (five benchmarks ignored by default), Linux native build, wasm32 check and
Trunk release build passed. All five ignored release benchmarks also passed.
On this host, 10,000 strokes: index build 8.86 ms, 2,000 partial samples 5.11 ms,
commit 10.65 ms; 100,000-segment path: index 4.72 ms, 2,000 samples 8.86 ms.
Host load affects these CPU measurements; they are not input/display latency
measurements. No interactive runtime or physical stylus smoke was performed in
this follow-up. Existing headless controller/UI regression tests passed.

## Selection/Lasso acceptance follow-up (#23)

The top-toolbar controls, pressure-envelope picking and full-envelope lasso were
already implemented by PR #28. The follow-up changes canvas Escape to cancel a
live gesture and clear membership/bounds/outlines together. It adds four tests in
`selection_tests.rs` using actual ordered egui pointer/key frames:

- Idle and active additive-lasso Escape on both layouts; late pointer release
  cannot select/commit; original vectors, revision, undo sequence and cached mesh
  Arc remain unchanged. The active-lasso assertion failed before the fix.
- Single/multiple selection at 0.25×/1×/4× with view offsets; a point inside a
  diagonal AABB but outside its ink is rejected, and screen-point tolerance stays
  consistent with visible ink width.
- Outside-paper click and lasso-start rejection, contrasted with the same logical
  positions on an unbounded Whiteboard; ownership and history stay unchanged.
- Cancel lasso by changing tools, draw a dot, select it, erase in both modes,
  undo and switch to Hand without creating accidental ink.

Performed: fmt check, Clippy (`--locked --all-targets -- -D warnings`), full tests
(102 passed, five ignored), Linux native build, wasm32 check and Trunk release
build. All five ignored release benchmarks passed. On this host, indexed lasso
containment on 100,000 points/4,000 polygon edges took 48.94 ms; 10,000-stroke
partial erasing took 8.00 ms for 2,000 samples and 13.99 ms commit. Benchmarks ran
alongside other work; timings are host-dependent CPU observations, not hardware
input/display latency or a cross-device guarantee. Drawing hot paths are unchanged.

Actual Firefox 157/WebGL2 release app, controlled through WebDriver BiDi: created
scratch Page and Whiteboard PDFs, cancelled export dialogs, drew two strokes,
selected by click, Shift-added on Whiteboard, watched live lasso, completed lasso
and pressed Escape during another live lasso. Inspected before/after captures:
all outlines disappeared, pointer release did not restore selection, both vectors
remained. Ctrl+A/Escape, dark appearance, tabs/Explorer and 480×360 layouts also
worked. No bottom drawing toolbar appeared. Session captures are under
`/tmp/xitoc-selection-*.png`; these are local test artifacts, not saved note data
or committed fixtures. Headless browser mouse events do not verify physical pen,
interactive native input or Windows/macOS runtime.

Manual reproduction: run `cargo run --locked` or `trunk serve`, create scratch
notes of both kinds, draw multiple strokes, click Selection and Shift-click another
stroke. Click empty canvas to clear. Select Lasso, enclose strokes, release, then
start another lasso and press Escape before releasing. Both the lasso and existing
selection must disappear without changing ink. Repeat after zoom/pan, with both
themes and a narrow window; switch to Pen/Hand/both erasers and exercise undo/redo.
Text editing and open popovers must retain their own shortcuts. Ink remains
memory-only; do not discard drawings you need to keep.

## M1.4 object manipulation and clipboard

`manipulation_tests.rs` runs through the shared Canvas controller and real egui
frames. Coverage includes:

- Group rotation at 0.25×/1×/4×, raw points/style/pressure/IDs/order/ownership,
  unchanged committed revision during preview, one commit per release and exact
  undo/redo. Vertex positions are compared with an independent view/placement
  mapping; base mesh Arcs and idle preview Arcs are retained.
- Shift snapping, including pressing/releasing Shift without moving; Escape/late
  release cancellation; full-turn angle unwrapping near 1e12 coordinates and
  view-change cancellation.
- Page rotation rejection, 1/10-point keyboard nudges, ownership, proportional
  off-axis corner drags with/without Shift and a 1-point longest ink extent floor.
  Handwriting intentionally has no independent X/Y stretch mode.
- Cut/Paste across all Page/Whiteboard source/target combinations, fresh IDs,
  complete captured style/placement, group offsets, native Cut-event/shortcut
  deduplication, session fallback, delete and exact undo/redo. Oversized Cut keeps
  objects, history, selection and the preceding clipboard untouched.
- Text focus, modified navigation keys and active gestures retain input priority.
  The complete rotation handle hit target stays outside contextual controls; this
  regression failed with the earlier toolbar clearance and passed after the fix.

Performed checks: formatting, Clippy with warnings denied, 111 tests passed
(six ignored benchmarks), Linux native release build, wasm32 check and Trunk
release build. All six ignored release benchmarks passed. The rotation fixture
(2,000 strokes/40,000 samples) measured 44.01 ms first preview, 12.15 ms subsequent
changed frame and 5.45 ms idle preview on this host during concurrent builds.
Existing erasing/smoothing/lasso benchmarks passed too. These CPU observations do
not certify physical-device/display latency. Ordinary drawing bypasses rotation
preview transforms; live moves/resizes retain the original layer-transform path.
The Linux release executable stayed alive for an eight-second timed startup with
no emitted errors; that is not interactive native manipulation verification.

Manual reproduction:
1. Create scratch Page/Whiteboard notes. Draw several strokes, including supported
   pressure input and translucent presets; select a group by Shift-click or Lasso.
2. Drag ink, then a corner. Check relative placement, uniform nib/pressure scaling,
   off-axis drags/Shift and the minimum extent. Undo/redo each completed gesture.
3. Drag the round handle above the group through a full turn; Shift snaps to 15°.
   Change Shift while stationary. Escape cancels and clears; release must not
   commit. Repeat near page edges, after pan/zoom and far from Whiteboard origin.
4. Use Ctrl/Cmd+D/C/X/V, paste into the other document type, Delete/Backspace,
   arrows and Shift-arrows. Check fresh selected copies, undo/redo, exact styles
   and preserved page ownership. Use Edit/right-click rotation and clipboard actions.
5. Repeat with light/dark and narrow windows; edit preset names and ensure Cut/
   arrows stay in text input. Toolbar remains below tabs; ink is memory-only.

Physical stylus, interactive native manipulation/system clipboard durability,
Windows/macOS runtime and low-end-device latency need their corresponding devices.

Actual Firefox 157/WebGL2 release-app checks: scratch Whiteboard drawing, group
rotation commit, rotation undo/redo, Ctrl+D offset duplicate/undo, Cut leaving an
empty board and Paste restoring the group; cross-document paste into a Page Note,
Shift-snapped rotation there, 1/10-point keyboard nudges, dark theme and 480×360
layout. Inspected before/after captures under `/tmp/xitoc-manip-*.png` (session
artifacts, not committed notes/fixtures). Initial browser testing reproduced native
page Select All starting a browser drag and swallowing release. The canvas A/D
key-default and dragstart guards fixed the observed event stream. A fresh load of
the final packaged HTML passed DOM assertions: canvas Ctrl+A, Cmd+D and native
DragStart are prevented, but a separate text field's Ctrl+A is not prevented.
Clipboard key defaults remain available to eframe's native Copy/Cut/Paste events.
This browser verification is headless mouse/keyboard input, not physical pen or
interactive native clipboard certification.

## Unified Selection (#34, 2026-11-04)

Automated gates: fmt, Clippy `-D warnings`, 117 tests pass; seven manual benchmarks
ignored by the normal suite. Native release build, WASM check and Trunk release
build pass. New tests cover both layouts, all four rectangle diagonals, full versus
partial envelope selection, Shift/Alt area membership, zoom/pan, repeated Shift
clicks, both-mode movement/undo/redo, direction changes/Escape, rotated objects,
zero-width containment and exact crossing rejection for empty bounds overlap.
The toolbar event test opens the actual dropdown, selects Lasso and recalls it.
Existing lasso, resize/rotation, clipboard, focus and drawing regressions pass.
`cargo test --release indexed_rectangle_large_selection_performance -- --ignored --nocapture`
passes: 2,000 objects / 100 warmed samples in 27.56 ms (geometry only, host dependent).
A timed Linux native release launch remained alive without errors until timeout.

Manual review procedure:
1. Create a Page Note and a Whiteboard; draw separated, overlapping and diagonal ink.
2. Select using the single top Selection button. Open its arrow and verify Rectangle
   and Lasso choices; switch to Pen and back to verify mode recall.
3. Click ink, Shift-click twice (membership stays), Alt/Option-click to subtract,
   then click empty space to clear. Drag selected ink to move its group.
4. Drag empty canvas left-to-right in both vertical directions: solid blue and only
   complete envelopes. Reverse horizontal direction: dashed green and crossing ink.
   Reverse direction during a drag; verify immediate policy/preview changes.
5. Repeat under zoom/pan and with Shift/Alt captured at pointer-down. In Lasso mode,
   enclose complete ink, add/remove regions, then repeat without reselecting the mode.
6. Resize/rotate (Shift snaps), duplicate/copy/paste/delete and undo/redo. Escape
   cancels gestures; text and popup focus retain shortcuts. Verify both themes and
   narrow layout. A window manager reserving Alt-drag may require rebinding that OS
   gesture; the app cannot receive events intercepted before its input pipeline.

Interactive Windows/macOS, physical stylus and native gesture performance still
require those devices. Build/controller checks do not claim those observations.

Firefox WebDriver BiDi smoke on the rebuilt WASM app: fresh-load document creation,
single top Selection control and Rectangle/Lasso dropdown, drawing two strokes,
solid blue containment excluding the partial stroke, dashed green crossing
including both, and lasso selecting one while retaining Lasso/transform handles.
Screenshots: [dropdown](screenshots/unified-selection/dropdown.png),
[containment](screenshots/unified-selection/containment.png),
[crossing](screenshots/unified-selection/crossing.png),
[lasso](screenshots/unified-selection/lasso.png). Desktop/browser modifier paths
are covered by the shared ordered-event tests; this smoke did not interactively
exercise every modifier, both themes or Windows/macOS window-manager bindings.


## Object flipping (#33, 2026-11-04)

Performed checks: `cargo fmt --all -- --check`, Clippy with `-D warnings`,
124 passing tests (seven ignored manual benchmarks), native release build,
WASM check and Trunk release build. The Linux native release launch stayed alive
without errors until its deliberate eight-second timeout.

New coverage in `flip_tests.rs`, `object.rs` and `ui/selection_controls.rs`:
horizontal/vertical single/group flips on both layouts at 0.25×/1×/4× view scale;
rotated/scaled smoothed pressure ink; unchanged IDs/raw samples/styles/widths,
bounds and unselected Arc/cache reuse; exact one-step undo/redo and double-flip
geometry; far-origin placement composition/inversion over every reflection parity;
legacy/defaulted semantic snapshots; clipboard and subsequent move/resize/rotate,
partial erasing; atomic Page rejection; right-click group/unselected/empty behavior
from Rectangle/Lasso/Pen/Eraser/Hand and actual Transform submenu command routing.
Existing drawing, selection, rotation/resize, clipboard and focus tests pass.

Actual Firefox packaged-WASM smoke created a Whiteboard, drew asymmetric strokes,
selected both, right-clicked one without losing the group, opened Transform and
clicked Horizontal flip. Undo restored the original drawing; Redo restored its
reflection; Vertical flip then reflected the group vertically. A DOM assertion
confirmed eframe prevents default `contextmenu` on the canvas (the handler is
canvas-scoped). Drawing-region pixel crops match exactly for before versus Undo
and horizontal flip versus Redo. The five flip/menu tests also pass in release mode.
Review screenshots: [before](screenshots/object-flipping/before.png),
[Transform](screenshots/object-flipping/transform.png),
[horizontal](screenshots/object-flipping/horizontal.png),
[undo](screenshots/object-flipping/undo.png),
[vertical after horizontal](screenshots/object-flipping/vertical.png).

Manual review:
1. Create Page/Whiteboard notes, draw asymmetric strokes and select one or several.
2. Right-click a selected stroke (group stays), an unselected stroke (only it is
   selected), then empty canvas (no content edits). Transform is disabled when
   nothing editable is selected. Repeat from Pen/Eraser/Hand.
3. Choose Transform → Flip Horizontally / Flip Vertically. Check mirroring around
   the collective box center and unchanged pressure/color/width/smoothing.
4. Rotate and resize ink first; repeat flips under zoom/pan. Flip twice on one
   axis to restore geometry. Undo/redo each flip and verify selection/identity.
5. Move/resize/rotate, copy/paste/duplicate/delete and erase after flipping.
   Try Page edges: a flip that moves a centerline outside paper must fail intact.
   Check light/dark and narrow windows; the top tools/tabs/Explorer stay in place.

Interactive native gesture behavior, Windows/macOS, physical stylus and exhaustive
browser theme/device-latency checks still require their devices. The native
startup check is not an interactive native manipulation certification.


## Basic shapes (creation slice of #24, 2026-11-04)

The actual repository issue is #24 “[M1.5] Shapes and Styling”, with no comments;
no separate “Basic Shape Creation” issue exists. Its styling/embedded-text criteria
remain open. This slice implements the user-requested eight-form geometry and
shared editor integration, not those excluded features.

Performed checks: formatting, Clippy `-D warnings`, 132 active tests passing
(seven manual benchmarks ignored in the ordinary suite), native release build,
WASM check, Trunk release and a timed Linux launch with no startup errors before
its deliberate eight-second timeout. All seven ignored release benchmarks pass
when explicitly run. Under concurrent build/benchmark load: 2,000-object rectangle
100 previews 95.46 ms; 2,000-stroke rotation unchanged preview 2.67 ms / changed
6.32 ms; 10,000-stroke warm sparse eraser 200 samples 10.25 µs. These CPU records
are host-dependent observations, not frame/device guarantees or controlled
before/after comparisons. Incremental common-store appends preserve the ink fast
path; shape meshes reuse Arcs on idle frames.

Automated shape fixtures (`shape.rs`, `shape_tests.rs`) cover all eight forms in
all four drag quadrants, both layouts and 0.25×/1×/4× view scales; live uncommitted
previews, creation/select/undo/redo; Shift proportions and line angles; click/zero
size/Escape/focus/view/tool cancellation and preview-cache cleanup; semantic JSON
validation/normalization; fill/no-fill, rounded/ellipse/triangle geometry and
shaft/head hits; mixed topmost and directional/lasso membership; shared movement,
resize/rotate/flip, duplicate/clipboard/Cut/Delete and exact mixed order/history;
local box/endpoint edits after rotation/reflection under zoom and idle mesh reuse.
Mouse comparisons account for the actual f32 screen coordinates entering egui.
Existing ink, pressure, eraser, clipboard, reflection and focus regressions pass.

Actual Firefox packaged-WASM pointer smoke:
- Created all eight forms from the real four-column top picker on a Whiteboard.
- Edited an arrow endpoint and independently resized a rectangle corner.
- Selected all, duplicated the group, then Undo restored the original eight.
- Inspected dark appearance and 480×360 layout with Explorer/tabs and the top
  picker visible; Hand remains reachable through View/Space-drag at narrow widths.
- Created a Page Note and inserted a rectangle and freestanding arrow on paper.
- Captures: [picker](screenshots/basic-shapes/picker.png),
  [eight forms](screenshots/basic-shapes/eight.png),
  [endpoint](screenshots/basic-shapes/endpoint.png),
  [corner resize](screenshots/basic-shapes/resized.png),
  [duplicate](screenshots/basic-shapes/duplicate.png),
  [dark](screenshots/basic-shapes/dark.png),
  [narrow picker](screenshots/basic-shapes/narrow-picker.png),
  [Page Note](screenshots/basic-shapes/page.png).

Manual review:
1. Create scratch notes of both kinds. Choose each Shapes glyph and drag in every
   direction. Hold Shift for square/circle or 45° segments. Escape cancels;
   clicks/degenerate drags must not create accidental objects.
2. Click shapes/ink, Shift-add and Alt-remove. Test left-to-right containment,
   right-to-left crossing and lasso, including no-fill interiors and diagonal
   lines/arrowheads. Confirm mixed topmost order and Ctrl/Cmd+A.
3. Move, rotate, flip and resize selected groups. For one box, drag its local
   corners (Shift preserves aspect); Circle stays circular. For a line/arrow,
   drag either endpoint (Shift snaps angle), including after rotation/reflection.
4. Duplicate/copy/paste/Cut/Delete and undo/redo. Check ID/style/order preservation,
   Page ownership/edges, pan/zoom/DPI and text-focus shortcut isolation.
5. Inspect both themes, narrow View/Hand and picker keyboard focus. Closing dirty
   shapes must use the same discard guards as ink. Do not expect PDF ink/shape
   saving, embedded text, formatting controls or magnetic attachments.

Interactive native manipulation, Windows/macOS/physical stylus, exhaustive
browser keyboard/high-DPI devices and low-end latency still require those devices.
Ink erasers intentionally remain ink-only; Delete/Cut removes semantic shapes.


## Shapes dragging regression follow-up (2026-11-05)

Three regressions were reproduced as failing tests before the fix: a rotated
singleton body hit an invisible legacy group resize corner; off-center endpoint
and corner grabs snapped to the pointer; changed movement previews replaced base
shape mesh Arcs. The fix shares the ink graphics-layer movement preview, excludes
hidden singleton resize targets and applies handle displacement to its original
position. Semantic document snapshots remain unchanged until release.

`shape_drag_tests.rs` covers all eight forms over 512 body-drag combinations:
Page/Whiteboard, 50/100/200/400% zoom, pan, rotation and single/multiple selection.
Pointer sequences include repeated positions, reversals, idle frames, exact layer
tracking, preserved styles/dimensions/IDs, one-entry undo/redo, mixed ink/shapes,
clicks, Escape, focus/tool handoff and net-zero movement. Handle-offset regressions
cover box and endpoint editing at all four zoom levels.

Passed: formatting check, Clippy all-targets with warnings denied, all-targets
unit tests (138 passed, eight ignored), native release build, WASM cargo check and
Trunk release build. Explicit release preview benchmarks both passed: existing
2,000-stroke rotation (initial 27.509 ms, idle 3.103 ms, changed 5.099 ms) and
1,000-ellipse movement (40 changed frames in 350.200 ms, all base meshes reused).
These are CPU egui harness timings, not display latency or frame-rate guarantees.

Actual Firefox packaged-WASM pointer smoke created and moved all eight forms,
repeated/reversed drag positions, cancelled a drag and exercised undo/redo.
Each shape's repeated-position screenshot crop was pixel-identical. This browser
smoke used 100% zoom; the full zoom/pan matrix above is automated controller
coverage. Native release launched without startup errors during an eight-second
smoke check (timeout intentionally ended it). Interactive native dragging,
Windows/macOS, hardware stylus and device-specific latency remain unverified.

Manual: create each form, Select its body away from visible handles, then drag
from an off-center point. Repeat near a rotated shape's bounding-box corners,
with multiple shapes and ink selected, and at 50/100/200/400% after panning.
Check no initial jump, stable size/angle, accurate reversals and immediate tracking.
Drag visible corners/endpoints off-center to check resizing retains the grab
offset. Click without moving, cancel with Escape, then complete a move and
Undo/Redo; only the completed move should enter history.


## Persistent group dragging / viewport regression (2026-11-05)

Supersedes the first Shapes drag follow-up's incomplete viewport coverage. Before
production edits, two new tests failed: the preview's global clip shrank after a
50-point translation, and PointerGone discarded a held two-object drag. These
were visual clipping/reference-frame and lifecycle defects, not accumulated
movement-delta errors. The corrected shared painter replaces its clip with the
inverse viewport; the session retains frozen IDs/sources/view/revision and ignores
hover loss while preserving explicit release/cancellation semantics.

Five new tests cover global clip invariance, hover-loss continuation, actual mesh
submission for a mostly offscreen oversized shape, group cancellation/view changes,
and fast/coalesced pointer sequences over 50/100/200/400/800% zoom with and without
pan. The fast test includes seven selected objects (including an initially
invisible member), viewport-sized/oversized geometry, 50,000-point jumps taking
all members offscreen, stationary frames, return, and hover loss coalesced with
release. It verifies exact shared displacement, frozen snapshots, unchanged
rotation/scale/IDs/membership, one transaction and exact undo/redo. Existing
single/mixed/rotated shape, area selection, ink, eraser and history tests remain.

Passed: cargo fmt, Clippy all-targets with warnings denied, all-target tests
(143 passed, eight ignored), native release build, WASM cargo check and Trunk
release. Both explicit release preview benchmarks pass: 1,000 ellipses / 40
changed frames 343.947 ms total with all mesh Arcs reused; 2,000-stroke rotation
initial/idle/changed frames 28.422/3.138/7.708 ms. CPU harness timings are not GPU
latency or universal frame-rate promises.

Actual packaged-WASM Firefox gestures selected five shapes, moved slowly then
jumped hundreds of pixels per event, left the editor into the sidebar/top panel,
returned, released and undid/redid. A six-object selection including a 720×470
logical-point rectangle was tested at exactly 400% zoom (the enlarged rectangle
exceeds the viewport in both axes, with most area offscreen). Repeat-position
canvas crops matched pixel-for-pixel at 100% and 400%; undo matched the original
canvas, redo matched all five object-body crops, and explicit mouse pointercancel
restored the pre-drag canvas exactly. The browser cancellation test bypassed its
asset cache to load the updated inline bridge. See screenshots/shape-dragging.

Native release started without errors. Attempts to capture/control its desktop
window failed: the application uses the available Wayland desktop, while X root
capture returned X get_image error 8 and X window lookup found no XiToc window.
Native interactive dragging, physical input latency and Windows/macOS remain
unverified. Use the following manual protocol on a real desktop and browser:

1. Create five forms and select all; drag one selected body slowly, then make
   fast large jumps and reversals. Confirm fixed relative spacing and no scaling.
2. Pan, repeat at 50/100/200/400%, and create a rectangle larger than the viewport.
   At 400%, start from its visible portion, move until only a small part remains,
   release, then drag again from that visible part. Keep invisible objects selected.
3. While held, move the pointer into the sidebar/top panel and back; confirm the
   session continues. Release outside the editor and Undo/Redo the whole move.
4. Cancel a new move with Escape, genuine focus loss or browser pointercancel;
   check no geometry/history change. Click without moving: no history entry.
5. On Page Notes repeat after scrolling/zooming. Actual page edges constrain
   geometry; the visible scroll viewport must only clip graphics. Navigation or
   layout changes during a gesture safely cancel rather than rebase it.

## Shape styling and formatting (M1.5 slice of #24, 2026-11-06)

Automated coverage: 155 active tests passing, eight manual release benchmarks
ignored in the ordinary suite. New shape styling fixtures cover fill color/alpha/
no-fill, border color/alpha/width/enablement, solid/dashed/dotted rendering,
start/end/both/no heads through rotation/scale/reflection/endpoint editing,
clamped radius and later shrinking, semantic/default compatibility and validation,
clipboard suitability, untouched ink/unselected Arcs, IDs/geometry/order,
compatible batches, exact undo/redo, mixed initial values and redo truncation.
Controller fixtures verify captured creation defaults on both layouts at
50/100/200/400% zoom; cached renderer fixtures verify alpha and invisible
no-fill/no-border output at those scales. Existing dragging, offscreen clipping,
hover loss, group movement, local handles, selection/lasso, transforms, clipboard,
ink and eraser regressions pass.

Two formatting gesture regressions have focused coverage: mixed-to-common values
must preserve control identity/position, and a changed final slider sample on
release must merge with the preceding held-pointer samples. The latter was
reproduced failing before cleanup moved to end_frame. Displaying 0/1/35/64/127/
128/254/255 byte alpha must never modify it merely by rounding the displayed
percentage; a separate UI test guards against such implicit edits.

Performed checks: cargo fmt --all -- --check, cargo clippy --all-targets -- -D
warnings, cargo test --all-targets, native cargo build --release and cargo check
--target wasm32-unknown-unknown. Native release remained alive without errors for
a deliberate eight-second startup timeout. This is startup, not native interactive
input certification. Final Trunk release packaging is recorded below.

Actual packaged-WASM Firefox smoke created shapes, changed fill opacity through
a continuous pointer drag, used Undo/Redo, chose dashed borders, opened the canvas
Format submenu, created a freestanding arrow and selected Both ends. Inspected
the selection toolbar and opacity controls in Light/Dark at 1100×760 and the
wrapped toolbar at 480×360 with a partly offscreen selected rectangle. The main
drawing tools remain directly below tabs; Explorer and tabs retain their layout.
Visual evidence: [fill Light](screenshots/shape-styling/fill-light.png),
[fill Dark](screenshots/shape-styling/fill-dark.png),
[narrow](screenshots/shape-styling/narrow.png),
[Format](screenshots/shape-styling/format-menu.png),
[both heads](screenshots/shape-styling/arrowheads.png).

Manual verification:
1. Create all eight forms on Page and Whiteboard notes. Select closed forms and
   change Fill color/opacity, disable Fill, then restore it. Place shapes over
   handwriting to check source-over transparency and independent object styles.
2. Change Border/Line color, Width, Opacity and Solid/Dashed/Dotted; disable and
   restore borders. Repeat under pan/zoom and device scaling. Select mixed ink,
   boxes and segments: fill/radius/heads must skip incompatible content.
3. Select several differently styled rectangles. Drag a slider continuously,
   release at a new value, Undo once and verify all original mixed values. Redo
   restores the batch. Confirm opening any menu alone does not edit content.
4. Set None/Start/End/Both ends on segments, then move/resize/rotate/flip and edit
   endpoints. Adjust rounded radius, shrink its box, and check smooth clamping.
5. Repeat through right-click → Format, from Selection/Lasso and other tools.
   Confirm right-clicking a selected member preserves the group. Copy/paste,
   duplicate, delete, Undo/Redo and both erasers retain existing behavior.
6. Settings → Drawing → Default shape style: configure common style, radius and
   arrowheads; create more shapes and verify old objects are unchanged. Restart
   and verify preferences, without expecting any handwritten/shape PDF saving.
7. Repeat recent drag regression protocols above, especially partly offscreen/
   oversized objects and fast mixed-group movement. Test 480×360, both themes,
   keyboard focus and high-DPI devices on native and browser.

Windows/macOS runtime, physical stylus/high-DPI monitors, exhaustive interactive
native gestures and low-end device latency remain unverified. No magnetic
relationships, embedded text or PDF serialization are implemented.

Final `trunk build --release` completed successfully after the complete native/
WASM/check suite. The packaged application remains local-only for note content.

After the final build, a fresh Firefox session repeated a continuous fill-opacity
drag followed by one Ctrl+Z and Redo. RGB comparisons of the unobstructed shape
interior matched exactly before versus Undo and adjusted versus Redo; the adjusted
image differed from the original. This verifies the release/coalescing and
no-implicit-alpha-rounding fixes in the actual packaged application.

## Border rendering and color-picker correction (2026-11-06, PR #39)

Passed: formatting check, Clippy all-targets with warnings denied, 165 active tests
(eight manual benchmarks ignored), native Linux release build, wasm32 compilation
and Trunk release build. New fixtures verify cyclic rectangle edge/corner mesh
coverage at 50/100/200/400% with rotation, rounded/circle/ellipse continuity,
bounded acute joins, cross-corner joined dash lengths, full closing seam gaps,
equal closed dash periods, even nonoverlapping dots, density/degenerate bounds,
independent custom pattern lengths/thickness, legacy defaults, transform and
clipboard/duplicate/paste preservation, undo/redo, conditional UI controls and
interactive inline picker/hex changes without alpha/border mutation. Existing
smooth/offscreen/multi-object drag, selection/lasso/directional selection,
transform/clipboard, ink/preset/eraser and continuous-slider regressions pass.

Actual Firefox WASM reproduction: clicking the old Fill swatch dismissed the
parent menu and left no usable picker. The corrected inline picker remained open
while pointer changes to hue and saturation/value changed the selected fill.
Hex RGB #35A34D recolored that shape; a second rectangle's pixels stayed unchanged,
and the separate 24% fill opacity and blue border were retained. A six-object
border recolor to #A52B64 changed all outlines. One Undo restored all original body
pixels exactly; Redo restored all recolored pixels exactly (RGB crop excludes
menu/toolbar hover feedback). Dashed Style controls accepted dash 24/gap 8, while
Width still displayed the original 3 pt. Solid and Dotted conditionals are also
automated through real menu widgets.

The visual scene was seeded through the existing semantic clipboard event route
with six objects, then manipulated using actual pointer/key controls: solid and
dashed rectangles, dashed rounded rectangle, dotted circle, dashed triangle and
rotated dotted diamond. This is not certification of an OS system clipboard.
Final packaged-build screenshots inspect all six at 100%, and pan/zoom checks at
50/100/200/400%; zoomed solid corners remain fully connected. Additional 400%
dash/rounded/dot inspections are recorded with the captures below. The top drawing
toolbar, Explorer and tabs retain their existing placement.

Manual review:
1. Create the six forms above; disable fill to inspect their borders. Check every
   corner and seam while resizing/rotating/flipping and at 50/100/200/400% zoom.
2. Style → Dashed: set dash 12, gap 6, then 24/8. Check equal periods around the
   whole outline (closed fitting scales lengths uniformly). Change thickness and
   confirm requested dash/gap remain unchanged. Repeat for open lines/arrows.
3. Dotted: adjust spacing and diameter, including tight curves/skinny shapes.
   Check even distribution, no seam cluster and no geometric dot overlap. Solid
   must not show dash/dot controls; head triangles remain solid.
4. Fill/Border → Color picker: use hue/SV/RGB controls and custom hex RGB. Preview
   updates immediately, selection remains intact, and opacity stays independent.
   Repeat with mixed multi-selections and via right-click → Format and Settings.
5. Undo/Redo edits, including a continuous slider's final release sample; copy,
   duplicate and paste, transform objects, then reopen the formatting menus to
   verify custom values. Repeat on Page Notes; no PDF object saving is expected.

Interactive native Windows/macOS/high-DPI hardware and physical input latency
remain unverified; shared controller/mesh tests and native/WASM builds do not
certify those devices. No magnetic connectors or PDF persistence were added.

Captures: [six shapes](screenshots/border-correction/scene.png),
[working picker](screenshots/border-correction/color-picker.png),
[24/8 custom pattern](screenshots/border-correction/custom-dashes.png),
[unchanged thickness](screenshots/border-correction/thickness.png),
[50%](screenshots/border-correction/zoom50.png),
[400% solid corners](screenshots/border-correction/zoom400.png).
[400% dashed rectangle](screenshots/border-correction/dashed400.png) and
[400% rounded rectangle](screenshots/border-correction/rounded400.png).
Opaque pixel-run inspection of the rounded rectangle's straight top edge measured
49–50 px dashes (one-pixel raster rounding), consistent with uniform perimeter fit.
[400% dotted circle](screenshots/border-correction/dotted400.png) shows uniform
centers and round, separated dots after panning it fully into the editor.

## M1.6 straight magnetic connectors (2026-11-07)

Automated coverage includes all six closed shape kinds, four local ports,
rotation/reflection, far coordinates, one/both selected nodes moving, resizing,
multiple incident connections, endpoint reconnect/detach, safe deletion and exact
graph undo/redo. Clipboard tests check fresh IDs, internal reference remapping,
external reference detachment and cross-document Page placement. Validation rejects
self/missing/cross-surface references and unknown routing variants. A hub test
checks 80 incident edges and reuse of unrelated object snapshots.

Real egui controller tests exercise Page Notes and Whiteboards at 50/100/200/400%:
port creation, endpoint editing, live node-drag preview, cancellation, no-op clicks,
shape-over-connector hit priority, modifier selection, rectangle/lasso selection,
keyboard creation, page-margin ports, offscreen pointer movement and focus loss.
Coincident endpoint formatting preserves canonical arrowheads despite suppressing
their undefined direction in the render adapter.

Checks passed: `cargo fmt --all -- --check`,
`cargo clippy --all-targets -- -D warnings`, `cargo test --all-targets`
(177 passed, eight pre-existing ignored timing tests), `cargo build --release`,
`cargo check --target wasm32-unknown-unknown`, and `trunk build --release`.

Manual review:
1. Create three rectangles in either document kind. Select A; drag its right plus
   port to B, then connect B to C. Check live preview and target highlight.
2. Move, resize, rotate and flip B; both wires must track the correct local ports.
   Repeat with multi-selection and with nodes outside the viewport at 200/400%.
3. Select a wire away from shape bodies. Change color, opacity, width, dash/gap,
   dot settings and arrowheads using the existing contextual controls.
4. Drag a selected endpoint onto another closed shape, then onto empty space.
   Escape cancels. Shift-click adds and Alt-click removes selected objects.
5. Delete B: surviving wires retain their last positions as free endpoints.
   Undo restores B and its original relationships; redo repeats the detachment.
6. Copy A/B and their connector together: the pasted connector must reference the
   new shapes. Copy a wire alone: both endpoints become free.
7. Select two closed shapes and use the context command or Ctrl/Cmd+Shift+K.

These are straight connectors only. Orthogonal routing from issue #25 remains
out of scope. PDF persistence is still deferred to M2; no connector saving is
claimed. Native builds and shared tests do not certify native interactive input
or physical stylus latency.

The packaged WASM application was actually inspected in Firefox using pointer
and keyboard input. Three rectangles were created from the top shape picker,
connected A→B→C, then B was moved, resized and rotated. Both connections followed
its transformed local ports. Deleting B preserved the two free endpoint positions;
undo restored the node and relationships without adding the dependent wires to
the selection. Custom hex color and dashed styling were applied to one connector. An endpoint
was reconnected from C to A; Ctrl+Z and Ctrl+Shift+Z restored both attachment
states.
Rapid alternating pointer movements at 200% and 400% retained attachment while
the other nodes were offscreen. This is a functional browser check, not a
measurement of physical input latency.

Inspected captures: [ports](screenshots/magnetic-connectors/ports.png),
[live snapping](screenshots/magnetic-connectors/snap.png),
[rotation](screenshots/magnetic-connectors/rotated.png),
[deleted node](screenshots/magnetic-connectors/deleted.png),
[undo](screenshots/magnetic-connectors/restored.png),
[connector styling](screenshots/magnetic-connectors/styled.png),
[200%](screenshots/magnetic-connectors/zoom200.png),
[400%](screenshots/magnetic-connectors/zoom400.png),
[reconnected endpoint after redo](screenshots/magnetic-connectors/reconnected-redo.png).

## Advanced connector routing (#25, 2026-11-07)

All 192 active tests pass, with eight existing ignored timing tests. Those eight
also pass when explicitly run in release mode. Fmt, Clippy with warnings denied,
native release, WASM check and Trunk release pass. New domain tests cover aligned/
diagonal and exterior orthogonal routes, automatic/fixed ports and hysteresis,
local obstacle clearance, exact cubic tangents, smooth adaptive geometry, route
hits/regions, manual edits, parameter validation/round trips, clipboard remapping,
transform preservation, exact history and whole-path dash measurement. Real egui
controller tests cover manual handles/cancel/history on both layouts at
50/100/200/400% with panned views; unrelated curve meshes retain Arc identity.

Actual Firefox packaged-WASM review created four rectangles through the top shape
picker, connected them A→B→C→D, retained the straight A→B, changed B→C to orthogonal
and dragged its segment diamond, then changed C→D to curved and edited its control
point. All four rectangles were moved; D was resized and rotated. Manual paths
retained attachments. Undo/redo restored the tested movement. Shared custom hex
color changed only the curve; dash/gap sliders produced 27/10 logical points.

400% group movement exposed a filled-region rendering artifact in the first
package. Near-reversal bevel calculations were bounded and a deterministic
corridor mesh regression added. The rebuilt app was inspected again at 400%
with rapid alternating group drags and offscreen neighbors; the artifact was
absent and attachment remained intact. For the fresh-build repeat, the scene
created above was restored through XiToc's semantic clipboard event route. This
is not certification of the OS clipboard or a claim of physical input latency.
A Page Note also accepted a linked clipboard pair from that scene; its curved
control was edited and its target moved in light/dark appearance. This exposed
a control beyond curve bounds under the toolbar; placement now includes handle
bounds, with a real pointer regression proving it remains clickable.

Manual procedure:
1. Create four shapes and drag ports to make A→B→C→D. Select each connector away
   from shape bodies; Routing offers Straight, Orthogonal and Curved.
2. Drag a diamond on an orthogonal segment; drag either cubic control diamond.
   Move, resize, rotate and flip attached shapes. Manual adjustments must persist.
3. Toggle Automatic source/target anchor; move shapes across alignments. Explicit
   fixed ports must stay fixed. Reset Route removes only the current manual route.
4. Change color, width, alpha, dash/gap, dot settings and start/end/both/no heads.
   Patterns must carry across every elbow/curve subdivision.
5. Undo/redo modes, handles, anchors and style edits. Copy a linked group; pasted
   wires must reference pasted targets. Delete a target and undo.
6. Repeat in both layouts at 50/100/200/400%, dark/light and narrow windows. Rapidly
   move a selected connected group, including with neighbors outside the viewport.

Native interactive hardware testing remains unverified. Neither passing builds
nor shared controller tests certify Windows/macOS tablet input. Global obstacle
avoidance is intentionally absent: unrelated shapes may intersect routes, and
overlapping endpoint shapes may prevent local clearance. Manual rails may cross
shapes deliberately. Labels are excluded by #25; PDF persistence remains M2.

Inspected captures: [orthogonal edit](screenshots/advanced-connectors/orthogonal.png),
[cubic edit](screenshots/advanced-connectors/curve-controls.png),
[transforms/redo](screenshots/advanced-connectors/transformed-redo.png),
[custom dash/gap](screenshots/advanced-connectors/custom-dashes.png),
[corrected 400% group move](screenshots/advanced-connectors/zoom400.png),
[Page Note curve](screenshots/advanced-connectors/page-curve.png),
[dark Page Note](screenshots/advanced-connectors/page-dark.png).


## Editable text boxes — 2026-11-08

Preparation confirmed advanced routing PR #41 merged into main at 58a80ad.
Issue #26 has no comments and includes a shared shape-text dependency (#24);
this slice implements standalone boxes and reusable text primitives, not embedded
shape text, so it references #26 without closing it.

Executed checks:

- `cargo fmt --all -- --check`: passed.
- `cargo clippy --all-targets -- -D warnings`: passed.
- `cargo test --all-targets`: 216 passed, eight ignored performance tests.
- `cargo test --release -- --ignored --nocapture`: all eight passed.
- `cargo build --release`: passed; native application launched under an eight-second
  smoke timeout without startup errors (timeout exit is expected).
- `cargo check --target wasm32-unknown-unknown`: passed.
- `trunk build --release`: passed.

The 24 added tests cover semantic Unicode/style validation, clipboard preservation,
shared immutable content, real TextEdit focus and IME events, source/page ownership,
explicit newlines, wrapping/reflow, font faces, color/alpha/alignment, selection,
rotation/readable flips, undo chunks, menu focus transfer, mixed offscreen dragging,
50/100/200/400% views, monitor DPI independence and unchanged layout cache reuse.
The existing ink, eraser, shapes, selection and advanced connector tests also pass.

Actual Firefox GUI inspection used the packaged application, not a mock UI. Checked
first-click typing, explicit Enter/newlines, Latin/Greek/CJK text, width reflow,
24-point bold/italic/underline, custom hex blue, center alignment, double-click
re-editing, text selection/plain-text copy versus object copy, paste menu and undo,
object identity preservation, rotation, a mixed text/two-shape/connector drag and
undo, 400% rendering/rapid dragging, Page Notes, light/dark themes and a 480px layout.
The final packaged build was separately checked for Page Note creation, immediate
focus, multiline Unicode text, contextual formatting and responsive layout.
Screenshots are in [screenshots/text-boxes](screenshots/text-boxes).

Browser clipboard commands were intercepted by the test harness to observe copied
content and exercise the in-app text fallback; this does not verify OS clipboard
permissions or interoperability with every browser. Native OS IME composition,
physical keyboard/clipboard integration and Windows/macOS interactive behavior
remain manual verification items. egui IME events are covered in controller tests.
Rotated text edits in a labeled upright overlay and returns to its stored rotation.

Manual reproduction:

1. Create a Page Note or Whiteboard. Choose T in the top toolbar, click the canvas,
   and type immediately. Use Enter for explicit paragraphs; test café, Greek and CJK.
2. Escape to select the object. Drag its right-edge width handle: words reflow
   without stretching letters. Double-click to edit; drag inside to select text.
3. Open Text in the contextual toolbar. Change family, size, bold/italic/underline,
   color/hex, opacity and alignment. Check undo/redo and mixed text formatting.
4. While editing, use Ctrl/Cmd+A/C/X/V and arrow/delete keys. Escape, then use the
   same copy/paste shortcuts to duplicate whole objects with new IDs.
5. Rotate and flip the box; glyphs remain readable on flips. Select it together
   with shapes/connectors, drag rapidly and partly offscreen, undo and redo.
6. Repeat at 50%, 100%, 200%, 400%, after panning and on both document types.
   Verify existing connector routes, pen and erasers still work.

Text remains editable in memory. PDF saving/reopening editable content is outside
this milestone and must not be inferred from the document’s .pdf filename.

## Rich text upgrade — 2026-11-10, continued PR #42 (historical)

This records the prior decorative Box iteration. The Text/Paragraph correction
below supersedes its styling UI and manual steps; those features are removed.

Regression coverage extends the existing 216 active tests with 15 tests (231
active, eight separately runnable performance tests). Coverage includes mixed
families/sizes, selected-word/property-only patches, grapheme/Unicode symbol
formatting, insertion between runs, deletion across runs, rich session paste,
paragraph/style preservation, shared rich undo, native catalog/missing fallback,
preview navigation/cancel/single commit, all eight local handles with rotation at
50/100/200/400%, stable release history, padding-layout invalidation, captured
new-box defaults, and actual formatting-widget focus/typing behavior. Existing
multi-object offscreen drag, connectors, routing, shapes, ink/eraser and layout
regressions remain active. The eight release performance tests were explicitly
run and passed (including cached group/shape movement).

The packaged Firefox application was exercised through real pointer/keyboard
input. Created a Whiteboard, typed “Hello beautiful world”, selected only
“beautiful”, previewed Sans/Mono with Down, canceled with Escape, then confirmed
Mono with Enter. Changed only that word to 32 pt and #D02A40 through numeric/hex
controls; Hello/world retained their original family, size and color. Verified
left/right-edge reflow, four corner gestures and undo, proportional corner Scale,
paragraph alignment, background and border controls. Captures live under
screenshots/rich-text/. This is actual application GUI observation, not just model
or mocked widget testing. The initial freeze reproduction is covered by a failing-
before/fixed-after real Canvas test.

Manual repeat procedure:

1. Create a Page Note or Whiteboard, use T, and type the example sentence.
2. Select “beautiful”; Text → Font opens the browser. Use arrows/Escape, then
   reopen and use arrows/Enter. Check that surrounding words remain unchanged.
3. In Text enter a size and custom hex RGB, toggle bold/italic/underline, then
   replace/insert text, copy/paste within XiToc, and undo/redo.
4. With a caret only, choose a different style and type: existing letters stay
   unchanged. Select mixed spans and verify mixed controls; change only color.
5. Escape editing. Drag each of eight handles, then undo/redo. Rotate the box and
   repeat. Check repeated positions, offscreen excursions and release ownership.
6. Box → Reflow/Scale: corners in Scale keep aspect and mixed size proportions;
   edges still reflow. In Settings → Text change the default, create another box,
   and confirm existing boxes retain their mode.
7. Use Block alignment/spacing and Box fill/opacity/border/pattern/radius/padding.
   Re-edit and verify all source remains accessible after wrapping.
8. Repeat at 50%, 100%, 200%, 400%, both layouts, light/dark and narrow windows;
   include mixed groups containing ink, shapes and magnetic connectors.

Limits: Windows/macOS native interactions, physical IME/tablet/clipboard hardware,
and an exhaustive GUI matrix of every operation on every platform are unverified.
Rotated text keeps its existing labeled unrotated editing overlay. Web fonts are
bundled-only (no queryLocalFonts bridge); native discovery uses installed supported
families with bundled fallback. XiToc session paste preserves rich data; external
HTML/RTF clipboard formatting is not imported. All text remains memory-only until
M2; no PDF round-trip or saved-rich-text claim is made.

Final checks on the upgrade source:

- `cargo fmt --all -- --check`: passed.
- `cargo clippy --all-targets -- -D warnings`: passed.
- `cargo test --all-targets`: 231 passed, eight ignored benchmarks.
- `cargo test --release -- --ignored --nocapture`: all eight passed.
- `cargo build --release`: passed; final binary startup ran under an eight-second
  timeout with no startup errors (expected timeout exit 124).
- `cargo check --target wasm32-unknown-unknown`: passed.
- `trunk build --release`: passed. A terminated parent and overlapping output-lock
  waits required collecting the completed child builds; an additional isolated
  `trunk build --release --dist target/rich-dist` also passed.

Firefox additionally verified actual 50/100/200/400% rendering and right-edge
resize/undo, including a partly offscreen 400% box. The comprehensive eight-handle,
rotation, both-layout and zoom matrix is automated; the GUI matrix is a subset.

The final isolated release package was served separately and rechecked for
first-click creation, retained selected-word formatting, virtual font-name preview,
arrow preview and Enter commit. The final preview/commit captures are included.


## Text/Paragraph correction — 2026-11-10, PR #42

Executed final checks:

- `cargo fmt --all -- --check`: passed.
- `cargo clippy --all-targets -- -D warnings`: passed.
- `cargo test --all-targets`: 240 passed, eight ignored performance benchmarks.
- `cargo build --release`: passed. Native release startup ran without errors under
  an eight-second smoke timeout (expected exit 124); native interactive input was
  not verified.
- `cargo check --target wasm32-unknown-unknown`: passed.
- `trunk build --release --dist target/format-dist`: passed.

New tests cover Left/Center/Right/Justify, word-gap geometry without letter
stretching, natural final/single-word rows, explicit breaks, Unicode, mixed fonts
and sizes, reflow at several widths, caret positions and gap hit-testing at
50/100/200/400%, single/multi-paragraph scope, exact inline-style preservation,
undo/redo and legacy decorated-object import without decoration output.
Full Canvas/widget tests preserve range endpoints and direction through font
opening, previews, cancel/commit, font size, bold/italic/underline, color entry,
Text/Paragraph switching, numeric line spacing and Unicode grapheme selection.
They inspect the actual selection backgrounds in rendered text meshes, prevent
preview keyboard input from moving the caret, and assert absence of Box controls.
Existing eight-handle rotated/zoomed Reflow/Scale, mixed-object drag, shape styling,
connector/routing, ink/eraser, clipboard and both-layout regressions also pass.

Actual GUI verification used the packaged Firefox application with real pointer
and keyboard input. Created “Hello beautiful world”, selected “beautiful” once,
previewed fonts with Down/Escape, then confirmed a font with Enter. Without
reselecting, entered 32 pt, applied bold and #D02A40. The word stayed highlighted;
Hello/world retained their styles. Repeated the sequence after double-clicking an
existing object (font change, 30 pt, bold toggle and #154DB0) with the same result.
Verified the UI contains Text and Paragraph only and has no decorative container.

Created a separate multi-line paragraph with an explicit final paragraph. Applied
Left, Center, Right and Justify, observing actual row changes. Justified eligible
rows reached both margins; the last line and separate final paragraph stayed
natural and left-aligned. Dragged the left grip outward: the left edge moved,
the right stayed anchored, and wrapping/justification updated. Actual undo/redo
restored alignment and width. Evidence: [screenshots/text-formatting-correction](screenshots/text-formatting-correction/).

Manual repeat:

1. Use T to create “Hello beautiful world”, finish, and double-click to edit.
2. Select only “beautiful”. Open Text → Font, navigate with arrows and cancel
   with Escape; reopen, navigate and confirm with Enter. Keep the word selected.
3. Without reselecting, change numeric size, bold/italic/underline and hex color.
   Confirm the exact same range stays highlighted and surrounding words keep their
   original properties. Switch between Text and Paragraph and change line spacing.
4. With a caret only, change a font property and type: existing characters stay
   unchanged. Paragraph alignment affects the caret paragraph. With a multi-line
   selection, alignment/spacing affect all intersecting paragraphs only.
5. Type enough words to wrap and a separate paragraph using Enter. Apply each
   alignment. Justify expands word gaps on eligible rows; paragraph-final and
   single-word rows retain natural spacing. Resize from the left and undo/redo.
6. Check all eight grips, rotation, zoom and Paragraph → Reflow/Scale. Edges reflow;
   Scale corners preserve aspect and mixed-size proportions. Settings → Text still
   sets future defaults. Inspect shapes separately: their styling is unchanged.

Limits: unspaced scripts retain natural spacing; full RTL/bidirectional layout
remains an egui limitation. Web fonts remain bundled-only and external HTML/RTF
paste remains plain text. Native Windows/macOS hardware/IME interactions and an
exhaustive GUI matrix of every tool/theme/device are unverified. Rotated text
retains its labeled unrotated editing overlay. Editable text is still memory-only;
no PDF persistence, Shape + Text or label host was implemented.

## Mixed font-size scaling correction — 2026-11-10

Automated checks: `proportional_font_scaling_preserves_runs_and_reciprocal_sizes`
and `text_tab_is_read_only_for_mixed_sizes_and_selection_toolbar_scales_runs`.
They cover 12/18/30 pt independent runs, proportional + and reciprocal − without
geometric scaling, mixed-size panel initialization without document/history writes,
and undo/redo. Run with `cargo test --all-targets`.

Manual check: create one text object with 12 pt, 18 pt and 30 pt runs. Select the
object and press + then −; verify all sizes return to their originals and the box
geometry does not change. Open Text and Paragraph repeatedly; verify the size
control says `Mixed`, all sizes stay unchanged, and history is unchanged. Select
only the middle run, enter a size, verify the other two runs are unchanged, then
undo and redo.

## M1.9 Shape + Text regression

Automated shape tests cover supported-shape safe regions, excluded line/arrow
hosts, stable shape identity, shared rich formatting scope, shape resize/rotate/
reflect, clipboard/history, and magnetic connector attachment after movement.
The canvas editor test types into a shape-hosted session, formats only a selected
word, and verifies the selection remains highlighted and the object remains one
Shape. Run `cargo test --all-targets`.

Manual check: create a rectangle, double-click and type several lines; select a
word and apply font, size, bold, and color without reselecting. Change paragraph
alignment and shape vertical alignment, resize/rotate/flip, then duplicate and
connect shapes. Verify the text stays readable/editable, object IDs and magnetic
attachments behave normally, and overflowing content is retained and visibly
marked. Repeat on Page and Whiteboard surfaces and at multiple zoom levels.

## M1.10 Sticky Notes regression

Automated coverage verifies tool creation enters the shared Shape text session,
default/custom colors and settings migration, mixed text formatting, auto-height
and journal restoration, all eight resize grips under rotated placement and
0.5–4× zoom, manual-resize auto-height disablement, clipboard identity, and
magnetic connector anchors after resize/move/undo. Run `cargo test --all-targets`.

Manual check: create a note on both a Page Note and Whiteboard. Type multiple
paragraphs, format one selected word via Text | Paragraph, then change the note
color and verify the text styles stay unchanged. Resize from all eight grips,
rotate/flip, test auto-height and overflow near a Page edge, duplicate/copy/paste,
connect to a rectangle and move both objects. Repeat at 50%, 100%, 200%, and
400%, then undo/redo creation, text, appearance and geometry changes.

## M1.11 — Organization verification (2026-11-11)

Automated controller/model regressions in `group_tests.rs` cover grouping and
ungrouping with exact IDs/order/history, nested regrouping and edit scopes,
world-space move/proportional resize/rotation/both flips, raw ink and rich mixed
text/sticky content, internal links and links between different groups, clipboard
remapping/external detachment, child and ancestor locks/unlocking, all four Arrange
commands and multi-selection order, geometry hit priority, area-selection scope,
actual Ctrl/Cmd+G/Shift+G, double-click then text editing/Escape, fragment order
when partially erasing within a group, and frozen offscreen dragging at 50/100/200/
400% zoom. Forest fixtures reject cycles, missing/duplicate children and ownership
mismatch. Existing connector/text picking tests now check canonical z-order, with
Arrange bringing a shape/text above a crossing wire.

Executed: cargo fmt --all (and --check), Clippy all-targets with warnings denied,
cargo test --all-targets -- --test-threads=4 (264 passed, nine ignored), native
release build, wasm32-unknown-unknown compilation and Trunk release build to
`target/grouping-dist`. Linux release stayed alive for an eight-second timed
startup, with no emitted errors, and was deliberately terminated by timeout.
The ignored nested-group movement benchmark was explicitly run in release mode;
it asserts reuse of all 1,000 base shape meshes and no committed revisions during
40 changed preview frames. Timings below are host CPU observations, not device
latency guarantees.

Actual packaged Firefox WASM checks: created a temporary session Whiteboard and
three rectangles, Ctrl+A then Ctrl+G, moved/resized the group, inspected enabled
Ungroup and disabled Group in its context menu, locked it and attempted a drag
(geometry stayed fixed), targeted Unlock, unlocked/moved it, rotated it using the
handle, duplicated it, double-clicked into the rotated group, double-clicked a
child and typed text, then pressed Escape twice to leave text and group editing.
The text remained on that rotated child. Captures are in `screenshots/grouping/`.
Explorer/tabs/top toolbar stayed intact. The browser export dialog was dismissed;
no durable note-save claim is made.

Limits: this actual browser smoke did not execute the entire requested rich-text/
three-magnetic-shape diagram sequence, Page Note workflows, 200/400% physical fast
mouse movement, both themes or native interactive gestures. Those logical paths
are covered by automated regressions, not claimed as physical GUI verification.
Windows/macOS/stylus/device latency and the full manual matrix remain manual
review work. No PDF organization round trip exists because PDF persistence remains
out of scope/M2.

Manual review: create three labeled rectangles, connect pairs magnetically, select
shapes and wires, group, then move/resize/rotate/flip/duplicate/copy-paste at 100%,
200%, 400%. Verify internal wires and a wire to an outside shape; repeat with that
outside shape in another group. Enter groups one level at a time and edit text/
sticky content; Escape exits text then one group level. Lock children and their
parent, unlock the parent and confirm child locks remain. Right-click locked
geometry to recover access. Overlap a new object and test all four Arrange actions
at root and within a group; unrelated contexts retain order. Undo/redo each action,
ungroup while retaining nested groups, and repeat on a Page Note. Confirm pen,
both erasers, selection modifiers, font runs, Paragraph/Justify, zoom/pan and
memory-only discard protections remain intact.

Corrected paired release benchmark: 1,000 objects / 40 changed frames measured
922.52 ms for nested groups and 1,112.82 ms for the flat multiple selection on
this host during build load. Both preserved all 1,000 base mesh Arcs and the
committed revision. The older flat fixture's magnetic ports could capture its
initial press; both now explicitly start and assert a frozen move session so
connector gestures cannot invalidate the comparison. No wall-time threshold is
used as a cross-device guarantee. Kernel perf sampling was unavailable under the
host's perf_event_paranoid=4 policy; temporary phase instrumentation was removed.

## M1.12 — Alignment, smart snapping and distribution (2026-11-11)

Executed checks: cargo fmt --all and --check, cargo clippy --all-targets with
warnings denied, cargo test --all-targets -- --test-threads=4 (289 passed, ten
ignored), native release build, wasm32-unknown-unknown check, and Trunk release
build to target/snapping-dist. A timed eight-second Linux release startup stayed
alive without emitted errors and was deliberately stopped by timeout.

The release-only cached candidate benchmark was run separately: 10,000 targets /
2,000 samples in 5.64 ms on this host during build load. Feature-storage pointers
remain unchanged across samples. This measures the snap query, not rendering or
device/display latency; no cross-device wall-time guarantee is claimed.

New pure/controller regressions cover all edge-to-edge and center-to-center
combinations on both axes, independent corrections, 4/8/12 screen-point thresholds
at 50/100/200/400%, 1.5× hysteresis/release/target retention, rapid sample changes,
unequal-size equal spacing and unsuitable rows/overlap rejection, grid/visibility/
object-mode independence, Alt bypass, guide reconciliation, far-origin precision,
six alignments and both distributions with fixed extremes/failure atomicity,
nested groups/current scope/child locks/stationary locked references, all connector
routes/manual settings/internal and external attachments, actual panned/offscreen
drags and one release undo, axis-aligned and rotated local resizing, anchored group
scaling, rich-run text reflow resizing, anchor crossing and near-parallel resize
rails. Preference fixtures cover schema-5/6 migration, validation, storage round
trip and default/session isolation. The existing pen/eraser/text/shape/selection/
rotation/flip/clipboard/group/lock/order/PDF safety suite also passes.

Legacy exact-displacement fixtures explicitly disable object snapping so they
continue to test their original transform contract; new enabled fixtures exercise
snapping through the same real Canvas controller. No drag engine or old safety
regression was removed to obtain passing tests.

Actual packaged Firefox checks used a temporary Whiteboard with five rectangles
of different sizes. Verified left-edge snapping and its thin vertical guide,
common-row equal spacing with two matching 158-point gap indicators, Align Objects
menu/applicable commands, Align Left, equal-gap vertical distribution and undo/redo.
Toggled Snap to Objects off, Snap to Grid on and Show Grid off; hidden-grid movement
still snapped. Grouped two shapes, entered the group, created a magnetic wire,
exited and moved the connected group near references. Inspected guide/attachment
behavior through fast pointer jumps at displayed 200% and 400% zoom, with part of
the 400% group offscreen. Alt removed the correction/guide during a held gesture;
release restored snapping without changing selection. Captures/index are under
screenshots/snapping. The browser export dialog was dismissed; no permanent-save
claim is made. No detached endpoints or selection loss appeared in the captured previews; these
observations do not establish physical input/display latency.

Limits: physical pen/mouse latency, Windows/macOS/native interactive gestures,
complete Page Note/themed/narrow GUI matrix, and every explicit alignment/resize
combination were not manually executed. Those logical paths use automated coverage;
actual browser observations above are a bounded smoke test. Content/snapping/group
PDF round trips remain out of scope/M2, and no autosave/recovery claim is made.

Manual review: create five differently sized rectangles plus rich text and a note.
Move near left/right/top/bottom/center references and then between two neighbors;
check guide stability and distance brackets. Hold Alt after drag start, then
release it; Alt-click should still subtract selection. Use Edit/context → Align
Objects for all six alignments, then distribute along each axis with enough space;
repeat with insufficient room and verify no movement/history. Group/nest objects,
connect internal and external shapes, lock references/children and verify scope,
protection and attachments. Resize local/rotated/proportional/text grips without
losing the opposite anchor or mixed font sizes. Toggle grid/display independently,
change sensitivity/spacing through Snap, and defaults through Settings → Snapping.
Repeat on Page Notes and at 50/100/200/400% after pan, with fast offscreen movement,
Escape cancellation and exact one-step undo/redo. Confirm Explorer/tabs/top toolbar,
pen, both erasers, styling, rich Text/Paragraph controls and save/discard guards.

Final Page Note boundary regression: a pointer sample far above the page uses the
clamped free proposal before solving snaps. Valid X/Y matches remain independent,
including a small legal inward Y correction; undo restores the exact source.

## M1.13 editable formula objects

Automated coverage: renderer fixtures for fractions, roots, superscripts/subscripts,
summations, integrals, limits, matrices, cases and aligned equations; malformed,
unsupported, deeply nested and over-limit source errors; formula source preservation,
edit undo/redo, clipboard fresh IDs, group transformation, locks, Page ownership,
color history merging, geometry bounds and readable flipping. Run the standard Rust
suite and native/WASM/Trunk checks; feature behavior does not establish PDF round-trip
support, which remains an M2 requirement.

Manual verification: use Formula (∑) in the top toolbar, enter and correct a formula,
check the retained preview/error behavior, finish then double-click to edit. Move,
resize, rotate, flip, recolor, reset scale, duplicate and copy/paste; group with shapes
and notes; verify locks, alignment/snapping, undo/redo and sharp vector output at
50/100/200/400% on Whiteboards and Page Notes. Check source copy/paste while the editor
has focus, Escape cancellation, matrices/aligned equations, and partially offscreen
placement. Do not infer persistent PDF formula storage from this in-memory milestone.

Executed in Firefox against the Trunk release build: created a browser-session
Whiteboard, used the TOP Formula tool, typed `E=mc^2`, observed the live typeset
preview, committed the formula, and double-clicked it to confirm the exact source and
preview reopen. This smoke test was at 100% zoom. Invalid-source visual recovery,
editing clipboard, styling, transforms, Page Notes, themes, and 50–400% visual sharpness
were not manually exercised. The browser-session document was not claimed as saved.

### M1.13 typography/configuration enhancement verification

Executed: `cargo fmt --all -- --check`, denied-warning Clippy, native shared-code
compilation, wasm32-unknown-unknown compilation and Trunk release packaging.
`cargo test --all-targets`: 302 passed, 12 intentionally ignored. New regressions
cover configuration order, custom-command overrides, exact source/newlines, unused
unsupported definitions, recursion/expansion/field limits, unknown preset fallback,
preferences persistence/migration, document isolation on both layouts, atomic
validation failure, configuration/geometry undo/redo, serde round trip, PDF encode
rejection, and real global Settings Apply with invalid-draft retention.

Texture regression paints at 50/100/200/400/800% and 1×/2× DPI, checks unchanged
frames issue no texture uploads, and checks textures respect the active GPU's
maximum side as well as the application cap. The test caught and fixed an actual
2048-pixel backend-limit violation; texture dimensions are now capped accordingly.
The ignored typography review-sheet fixture was run explicitly and visually
inspected: italic variables, upright sin/cos, Greek, fractions, quadratic radical,
summation limits, integrals, nested stretchy delimiters and matrix glyphs look
smooth and use real STIX outlines. This is a direct resvg/output inspection,
not a claim of physical monitor/input verification.

Manual recipe: open Edit → Settings → LaTeX, define a custom macro, Apply and
restart to confirm global preference storage. Enter an unsupported package command
and verify the error retains its text. Create one Page Note and two Whiteboards;
add formulas using the global macro. Open top Document Settings → LaTeX (inside
View on narrow layouts), override the macro in one tab, add paired wrappers, Validate
and Apply. Other tabs retain their configuration. Undo/redo restores configuration
and formula/group bounds in one operation; cancel an invalid draft without changing
objects. Verify source editing, recolor, move, resize/rotate, group/clipboard, and
sharpness at 50–800% on standard/high DPI. Verify default size/color changes affect
new formulas, quality changes rebuild textures, and dirty documents cannot export
an incomplete blank PDF. Formula/document edits remain memory-only until M2.

Remaining manual matrix: physical high-DPI screens and pens, Windows/macOS,
native interactive zoom/resize, and exhaustive Page/theme/narrow configuration
combinations. Build/unit evidence does not establish real-time device latency.

Additional executed checks: native `cargo build --release` passed. Firefox against
the packaged WASM app verified Settings → LaTeX layout, entering/applying
`\newcommand{\RR}{\mathbb{R}}`, creating a temporary Whiteboard, previewing
`\int_0^\infty e^{-x^2}\,dx=\frac{\sqrt{\pi}}{2},\quad x\in\RR`
and committing the editable formula. Browser export was cancelled; no saved-note
claim was made. Standard-DPI output was visually inspected. High-DPI behavior is
covered by the physical-resolution renderer regression; Firefox DPR emulation was
not treated as physical display evidence. The final renderer remains memory-only.
Reference captures are in `docs/screenshots/latex-quality/`. The release WASM is
approximately 18 MB before HTTP compression, a material distribution cost.

### Computer Modern font follow-up

The formula fixture suite now runs with bundled New Computer Modern Math Regular,
including fractions, roots, scripts, sums, integrals, Greek and scalable delimiters.
Additional regressions verify the bundled font has an OpenType MATH table and the
required mathematical glyphs, and that saved STIX preferences migrate to Computer
Modern while preserving size, color and preamble. Existing source, history,
configuration, cache/DPI and PDF safety tests continue unchanged.
The typography review sheet is regenerated for Computer Modern; the earlier global
settings screenshot records the initial STIX enhancement, before this font change.

Computer Modern validation: 304 tests passed (12 intentionally ignored), formatting,
denied-warning Clippy and wasm32 compilation passed. The explicitly run typography
review-sheet fixture was inspected with the Computer Modern face and retained as
`docs/screenshots/latex-quality/typography.png`. Trunk packaging uses the same
embedded font; no system font installation or note persistence is introduced.

### Latin Modern Math font selection

The renderer now uses bundled Latin Modern Math 1.959. The MATH-table/glyph fixture
and all math examples run against that exact font. Migration covers both STIX and
Computer Modern preset IDs without losing other settings. Full suite: 304 passed,
12 intentionally ignored; formatting, denied-warning Clippy and wasm32 checks
pass. The explicitly run typography review sheet was visually inspected and
replaced with Latin Modern Math output. GUST/LPPL attribution remains bundled;
obsolete New Computer Modern assets are removed. PDF persistence is unchanged.

## M1.13 configuration indicator and effective macro viewer (#48)

Automated coverage: Default/global-only/document-only/combined source labels,
explicit overrides with effective/shadowed provenance, conflicting and unsupported
macros, configuration refresh during editing, unchanged-preview reuse, independent
configuration inspection, exact source/cursor retention, last-valid preview on
error, and actual egui popover opening without document revision/history changes.
The widget regression also covers retaining the draft while Global Settings
suspends the canvas and while Document Settings is open.

Executed: cargo fmt --all -- --check; denied-warning all-target Clippy;
cargo test --all-targets (307 passed, 12 intentionally ignored); native release;
wasm32-unknown-unknown compile check. Manual steps are in LATEX_CONFIGURATION.md.
No additional physical native/browser interaction smoke is claimed for this slice.
Final Trunk release packaging also completed successfully. GitHub CI was pending
at the time of the local verification report.

## M1.14 image import and editable objects (#49)

Automated image coverage includes PNG/JPEG/WebP originals and alpha, JPEG EXIF
orientation, corrupted/unsupported/oversized input, oriented dimensions, all eight
resize grips/opposite anchors, free stretching, live Shift proportions, rotation/reflection, polygon
selection, real click/Shift/Alt input, lasso/rectangle geometry, Page/Whiteboard
ownership, opacity edit coalescing, grouping/ungrouping/locking/Arrange/alignment,
copy/duplicate/cross-document asset transfer, deduplicated clipboard resources,
source replacement, delete/undo/redo, content identity/interning/history retention,
retained-asset limits, screenshot-pixel paste and native dropped-file coordinates.
Controller gestures cover 50/100/200/400% zoom and partially offscreen dragging;
texture IDs and immutable asset references are reused through those gestures.
Frame-level regressions compare the image mesh, outline, eight resize grips and
rotation grip while the pointer is held, including stationary held frames, fast
movement, panned views and rotated/flipped images. They also compare release,
Escape, undo and redo frames, cover corner and edge resizing and rotation, and
verify collective bounds for two images, image mixed with rectangle, text or
sticky note, and a group containing an image.

To reproduce manually, insert and select an image, then drag its body slowly
and quickly. Pause with the button held and check all eight grips, the outline
and the rotation ring before release. Repeat at 50%, 100%, 200% and 400%, after
panning, and with a rotated image partly outside the viewport. Resize a corner
and an edge, rotate, then Shift-select a rectangle and drag both. While resizing,
pause with the pointer held and press and release Shift. The preview should
alternate between free and proportional dimensions about the same anchor.
After stretching, start a new Shift resize and check that it preserves the
stretched ratio. Reset dimensions restores the source proportions. Release,
Undo and Redo should all show an outline and grips at the corresponding position.

Executed on the isolated image worktree: cargo fmt --all -- --check,
cargo clippy --all-targets -- -D warnings, cargo test --all-targets (319 passed,
13 intentionally ignored), cargo build --release, cargo check --target
wasm32-unknown-unknown, and trunk build --release. All pass.
Explicit release image movement benchmark: 1,000 overlapping image objects /
40 changed frames, 76.66 ms on this host; one source asset and texture reused.
This is a local benchmark, not a cross-platform frame-time guarantee.

Browser observations and limits are recorded below. Native hardware clipboard,
physical desktop file drop, Windows/macOS dialogs, touch/high-DPI hardware and
maximum-size browser import latency are not claimed verified. Web first decode
is bounded but synchronous; extreme enlargement may expose the 2048-side display
texture cap. Original bytes remain intact. All images remain unsaved until M2.

Firefox release-package smoke at 1300×900 / 1× DPI: created a Whiteboard,
selected a PNG through the Image tool's HTML file input, resized a corner,
rotated via the shared ring, dropped WebP at a specified pointer location, and
used real Ctrl+C/Ctrl+V to copy an image object. A constructed image-clipboard
paste event exercised the browser bridge; Firefox strips files from its event
constructor, so the fixture supplied an explicit clipboardData file list. This
is browser event-adapter verification, not a claim of physical OS screenshot
clipboard testing. Native pixel-paste and file reads are also covered in tests.

Browser testing reproduced a dynamic toolbar-ID collision that switched to the
neighboring Sticky Note tool when opening Image formatting. Stable scopes now
isolate image insertion, image formatting and the sticky-note control; the final
packaged browser menu opens with selection intact. An actual egui regression
asserts the menu is visible, tool/selection survive, and history stays unchanged.
Screenshots under docs/screenshots/images record the observed states.

The final package also verified the opacity slider visually, image + rectangle
grouping, group movement, and Ctrl/Cmd+Z / Ctrl/Cmd+Shift+Z after copy/movement.
Additional Firefox checks on the final package: horizontal flip of the image
selection, opacity preservation through copy/paste, rectangle grouping, a pen
stroke above the images and Arrange → Send to Back. No native hardware interaction
is inferred from these browser checks.
The browser also reached the displayed 400% zoom level, panned to clipped image
content, and exercised repeated group dragging with undo/redo. High-DPI hardware
remains unverified; the screenshot is a 1×-DPI browser check.

## Shared rotation interaction (#51)

At 50%, 100%, 200% and 400%, pan the viewport and drag the ring on images, shapes,
ink, text, formula, sticky notes, and mixed or nested groups. The box and resize
grips should hide beyond the drag threshold. The ring should follow the preview
at constant radius and stay in place on release. Include an offscreen selection,
a full turn, a stationary Shift toggle and Escape. Double-click to reset and
undo/redo to compare exact placements. For nested groups, compare child-relative
angles and attached orthogonal and curved wires before and after rotation/reset.

At 50%, 100%, 200% and 400%, rotate a wide rectangle to 45° and compare all
four corners with the selection outline. Drag its right midpoint while moving
the pointer along both local axes. Only the local width should change without
Shift. Group two differently rotated shapes and a stretched image. Rotate the
group through a full turn and check the pivot, edge lengths, and ring offset.
Double-click the ring, then undo and redo to verify child-relative angles.

## M1.14 embedded file attachments (#53)

Use Insert → File Attachment to import a PDF, XLSX, ZIP, TXT, and unknown binary. As the
picker accepts up to four files per operation, use a second batch for the fifth.
Select and drag a card, resize an oriented side, reset rotation on the ring,
group with a shape and undo/redo. Copy a card into a Page Note and compare its
export to the original byte-for-byte after moving the source. Verify same-name
and same-content imports, export collision detection, locked cards and failed
imports. On native, check PDF, spreadsheet and text associations and rejection
of scripts. On the web, use Download and compare the saved bytes.

## M1.15 — Editable pen stroke appearance (#55)

Automated scenarios cover mixed-value controls, numeric width entry, pressure
ratios and missing samples, nested locks and group journal coalescing, lasso
membership, cache reuse after recoloring and mesh coverage at 50%, 100%, 200%
and 400%.

1. Create a scratch Page Note or Whiteboard. Draw several lines with different
   widths and colors. Choose Selection or Lasso and select the writing.
2. Check that the contextual toolbar appears near the selected writing. Open
   Stroke Color or Stroke Width and check the mixed values. Recolor via the
   picker or hex field and confirm widths and selection are retained. Undo and
   Redo. Select a shape alone, then clear selection, and check that the ink
   controls disappear both times.
3. Enter a base width in points, use ±, and drag the width slider. Check the
   centerlines are stationary, and Undo once after releasing a drag.
4. Draw a pressure-sensitive stroke with a supported pen. Double its base width
   and compare the variation. Toggle pressure off and back on. Repeat using a
   mouse stroke to verify that missing samples produce uniform width.
5. Draw one crossed stroke and lower its opacity to 40%. Its crossing should
   match the rest of the stroke. Cross it with a separate 40% stroke and verify
   the darker shared region. Repeat at 50%, 100%, 200% and 400%.
6. Group ink with a rectangle and style the group. Enter group-editing mode and
   style one stroke. Lock a nested group and confirm its contents are skipped.
7. Switch to Pen and draw again using the original preset. Test movement,
   rotation, resizing, duplicate and copy/paste on the styled ink.

Local validation passed all 342 active tests (13 ignored), formatting,
denied-warning Clippy, native release, wasm32 compilation and Trunk release.
The initial toolbar implementation was verified in packaged Firefox with
lasso selection, mixed color and width, numeric width, an opacity drag to 40% with
one-step undo/redo, and styling strokes in a group with a rectangle. The
separate-stroke overlap appeared darker than the self-crossing. Pressure
hardware was not used.

The contextual toolbar correction adds a selection-controller test for single,
rectangle, lasso, grouped and shape-only selections, numeric editing with
keyboard focus, and undo/redo. In packaged Firefox, selecting one stroke or
lassoing two strokes showed the nearby controls automatically. Recoloring kept
their mixed widths, entering width updated both strokes, and releasing a live
opacity drag produced one undo step that restored the mixed alpha values.

## Thick ink rendering (#57)

Run `cargo test --release ink_frame_benchmark -- --ignored --nocapture`
for the deterministic 1280×800 CPU workload. It drives the shared Canvas input
controller, live smoothing and mesh cache, then runs egui tessellation.
The canvas column includes input, UI traversal and new chunk tessellation. The
final tessellation column includes assembly of the visible mesh. Texture counts
are egui texture update requests. The harness excludes GPU submission, pixel
processing and display latency. Widths 25 and 60 are stress inputs for the live
renderer above the current 24-point preset limit. A 24-point preset can reach
60 screen points at 250% zoom.

Automated tests cover pressure peaks, stationary force, reversals, compact wide
meshes, continuity at chunk boundaries at 50%, 100%, 200% and 400%, and reuse of
stable live meshes. Existing controller tests cover lasso, selection transforms,
groups, partial erasing and undo/redo.

For a GUI check, draw with the widest permitted opaque and highlighter presets
on a Whiteboard, repeat at higher zoom, hold the pointer down for 15–30 seconds,
and draw over previously committed ink. Check caps and joins, perform a lasso
move and rotation, and undo/redo. For transparency, draw one crossing gesture
then a second separate crossing stroke. M1.15 should render the same-stroke
crossing at uniform opacity and the separate-stroke crossing darker.

## Phase 2 thick pen and highlighter rendering (#57)

Run the canvas fixture in release mode:

```sh
cargo test --release ink_frame_benchmark -- --ignored --nocapture
XITOC_INK_CASE='long highlight' cargo test --release ink_frame_benchmark -- --ignored --nocapture
```

`XITOC_INK_FRAMES=40` limits every workload for a paired comparison. The
fixture uses the actual controller, ordered synthetic input events, smoothing,
pressure, view caches and egui mesh assembly. It lays out a 1200×720 canvas
in a 1280×800 screen at 1× device pixel ratio, with separate zoom fixtures
at 200% and 400%. The default crossing trajectory supplies two samples per
frame. The rapid case supplies eight. The long cases supply 2,879 input
points over 1,440 frames, equivalent to 24 seconds at 60 Hz. The mixed scene
adds 36 ink strokes, 12 shapes, six magnetic connectors and six each of
images, rich text and LaTeX formulas. The repeated case draws 24 separate
overlapping highlighters. Transparent cases use 40% opacity.

Timings report mean, p95 and maximum, the controller plus canvas stage,
final egui tessellation/assembly, and mean time in the first and last
quarters. The last frame reports mesh vertices, triangles and draw batches.
Peak bytes represent the visible Glow vertex/index payload per frame,
excluding driver overhead and retained cache memory. Texture bytes sum
the RGBA deltas after warmup. Headless results measure CPU throughput.
Browser tests exercise input handling and WebGL submission separately.
Physical input-to-photon time, GPU execution time and allocator counts
require separate instrumentation.

Automated regressions exercise retained tile Arc identity, changing-tail
updates, coverage across tile boundaries, pressure and self-crossings at
50–400%, distinct per-stroke coverage, release mesh reuse and undo/redo
cleanup. The existing formatting, erasing, rotation and selection tests
continue to exercise editable stroke semantics.

For a GUI check, use a Whiteboard and a 24 pt pen or highlighter at roughly
250% zoom to reach a 60 pt screen footprint. Draw continuously for at
least 20 seconds and inspect the pointer endpoint, joins and release.
Cross a 40% highlighter over itself, then cross it with another stroke.
The second stroke should darken the overlap. Use a pressure stylus if
available, then lasso the ink, change its width and test undo and redo.

## Scientific Code Listings (#64)

- On both layouts import a UTF-8 Python file. Double-click the listing and
  confirm the unified dialog. Verify the Scientific default, all built-ins
  and a custom default after app restart. Check invalid directive text stays
  in the editor and Apply/Cancel have distinct results.
- Enter `1-20, 25-32, 35, 37` on a 50-line file. Verify exact lines and original
  numbers. Try overlaps, reversed ranges and out-of-range entries. Toggle the
  filename title and enter a custom title. Resize, change wrapping and type
  size, and navigate the whole listing using the canvas. Check page overflow.
- Use Browse and native direct path entry. Validate invalid UTF-8 and missing
  paths without changing the object. Atomically replace a link, rename it,
  then restore it. Check snapshot fallback and resumed sync while settings
  are open. Verify native polling and browser reselection.
- Exercise oriented resizing, rotation reset, groups, cross-document paste,
  locks, alignment and undo/redo. Verify refresh does not add a history step.
  Try thousands of lines, very long lines, and multiple listings.

## Scientific coordinate systems (#63)

- Insert the two number lines, first and four quadrants, and positive octant.
  Check the arrow directions and one origin zero. Add closed/open points and
  mixed-endpoint intervals. Turn grid, ticks and numeric labels on and off.
- Plot `x^2`, `sin(x)`, `1/x`, and `sqrt(x)` with independent styles and
  domains. Confirm functions remain clipped to the axes and poles remain split.
  Change ranges or zoom and confirm mathematical correspondence.
- In the octant plot `z=x^2+y^2` and `z=sin(x)*cos(y)`. Change azimuth and
  elevation. Rotate on the canvas, then reset rotation. Check the viewpoint
  remains fixed internally.
- Double-click the body and test live preview, invalid-expression feedback,
  Apply, Cancel, and undo/redo. Switch dimensions and recover inactive entries.
- Resize, group, lock, align, snap and paste between Whiteboard and Page Note.
  Verify logical placement, fresh clipboard IDs and no extra history entries.
  Exercise the desktop and browser builds.
- Check all independent label states: numeric off/zero on (default), both off,
  both on, and numeric on/zero off. Verify zero appears exactly once, remains
  when ordinary tick marks are hidden, and follows the origin after ranges and
  frame size change. Compare axis, zero and numeric labels with equation math
  typography, including a Greek label and a scripted label.
- Confirm the shorter resizable dialog retains three left tabs and a right
  preview. In TikZ Editor verify `xtick`/`xticklabels` state follows General,
  source edits update the checkbox, and no new source contains a standalone
  origin `\\node`.

Dialog/TikZ enhancement regressions cover the three left tabs with an always-
visible right preview, source generation and multiline source parsing, all five
preset representations, 1D marker and 3D surface extensions, axis range/color/
label and 2D expression/style edits, comments across graphical edits, invalid
and unsupported commands, last-valid preview retention, Apply/Cancel and one-
step undo. For manual GUI verification, edit an axis endpoint and a curve
expression/color in TikZ Editor, then confirm General/Functions and the preview
reflect them. Type an incomplete command, confirm the preview is unchanged and
Apply is disabled, correct it, Apply, and undo/redo. Repeat on native and WASM.

## Scientific rendering quality (#70)

Compare the same scene at 50%, 100%, 200%, 400%, and 800%. Include curved
width-60 pressure ink, straight thin ink, a crossing highlighter, equations
with fractions and radicals, sine and quadratic plots, and 3D axes. Repeat
at 1×, fractional DPI and 2×, including rotation and live-to-committed ink.
Check that a single highlighter does not accumulate opacity at its crossings.

Run `cargo test --release formula_zoom_comparison -- --ignored` for a CPU
comparison of the old and new texture coverage policies. The generated sheet
at `/tmp/xitoc-formula-zoom-comparison.png` has the old output on the left and
the new output on the right, from 50% to 800% top to bottom. This models the
bilinear sampling step and does not measure GPU output.

Run both revisions with `XITOC_INK_FRAMES=80 cargo test --release
ink_frame_benchmark -- --ignored --nocapture` for matched inputs, and run the
full long pen and long highlight cases for sustained drawing. These fixtures
measure controller and CPU tessellation time, plus visible mesh payload.

### Local release results

Baseline was main `4f4d8e9`. Timings below are CPU frame mean / p95 / maximum
in milliseconds. The short workloads use 80 frames. Long workloads use
1,440 frames.

| Workload | Before | After |
| --- | ---: | ---: |
| Width 2 | 0.067 / 0.149 / 0.891 | 0.027 / 0.051 / 0.075 |
| Width 8 | 0.034 / 0.064 / 0.161 | 0.037 / 0.059 / 0.091 |
| Width 25 | 0.047 / 0.079 / 1.174 | 0.044 / 0.058 / 0.291 |
| Width 60 | 0.029 / 0.047 / 0.098 | 0.039 / 0.057 / 0.060 |
| Pressure at 200% | 0.041 / 0.066 / 0.086 | 0.032 / 0.057 / 0.080 |
| Mixed canvas | 1.631 / 2.224 / 2.574 | 1.724 / 2.516 / 3.286 |
| Long width 60 | 0.274 / 0.659 / 0.885 | 0.294 / 0.784 / 1.175 |
| Long highlighter, median across three runs | 1.116 / 2.036 / 4.120 | 1.108 / 2.064 / 4.044 |

Worst observed long-highlighter frames across all three runs were 4.796 ms
before and 7.089 ms after. Its peak visible mesh payload fell from 457,912 to
431,208 bytes. Mean controller and canvas time on the long pen workload changed
from 0.041 to 0.046 ms. Its final egui assembly time changed from 0.233 to
0.248 ms. The benchmark does not measure GPU time, allocator counts, or
input-to-photon latency.

Formatting, strict Clippy, 382 passing tests with 15 ignored, native release,
WASM check and Trunk release passed locally. An isolated native launch stayed
running for eight seconds. The formula pixel comparison was inspected.
A full native visual comparison of writing and plots remains outstanding.

## Continuous ink and Whiteboard navigation (#72)

Run `cargo test --release stroke_geometry_diagnostic -- --ignored` to write
`/tmp/xitoc-stroke-geometry.svg`. The diagram shows the raw samples, derived
quadratic centerline and emitted opaque core triangles at 100%, 400% and 800%.
It is a geometry diagnostic rather than a GPU screenshot. Check deliberate
corners, short samples, pressure changes, self-crossing highlighter coverage,
and the transition from live rendering to committed ink.

Run `cargo test --release whiteboard_pan_benchmark -- --ignored --nocapture`.
The fixture uses an identical 1,200×720 viewport and camera path for each
revision with 100, 1,000, 5,000 and 10,000 strokes and shapes. Four warmup
frames are excluded. Mean, p95, maximum, paint preparation and final mesh
vertex count measure CPU work. They do not measure monitor frame rate or
GPU time. Locked geometry tests cover chunk caps and cache reuse at 800%.

### Local release comparison

Baseline `3a1e2c4` and the candidate used the same 36 measured camera steps
after warmup. The fixture contains opaque and translucent ink plus ellipses.
The results below exclude GPU presentation and input latency.

| Objects | Zoom | Before mean / p95 / max (ms) | After mean / p95 / max (ms) | Prepare before → after (ms) |
| ---: | ---: | ---: | ---: | ---: |
| 100 | 100% | 4.730 / 5.468 / 6.694 | 0.364 / 0.662 / 1.604 | 4.597 → 0.106 |
| 100 | 200% | 3.810 / 4.464 / 4.960 | 0.171 / 0.057 / 4.894 | 3.663 → 0.153 |
| 100 | 400% | 4.177 / 5.212 / 5.477 | 0.373 / 4.105 / 4.225 | 4.159 → 0.359 |
| 100 | 800% | 0.693 / 3.951 / 4.313 | 0.190 / 2.280 / 3.807 | 0.687 → 0.183 |
| 1,000 | 100% | 39.316 / 43.843 / 48.136 | 1.062 / 3.927 / 7.664 | 37.400 → 0.463 |
| 1,000 | 200% | 14.378 / 16.142 / 16.156 | 0.638 / 2.116 / 14.759 | 14.136 → 0.540 |
| 1,000 | 400% | 8.340 / 9.405 / 9.874 | 0.719 / 8.112 / 8.487 | 8.296 → 0.693 |
| 1,000 | 800% | 0.726 / 3.656 / 3.866 | 0.192 / 1.890 / 4.569 | 0.720 → 0.187 |
| 5,000 | 100% | 41.993 / 54.647 / 57.642 | 1.053 / 3.560 / 7.425 | 40.179 → 0.498 |
| 5,000 | 200% | 21.400 / 27.739 / 41.472 | 0.636 / 3.125 / 13.460 | 21.137 → 0.536 |
| 5,000 | 400% | 9.821 / 11.465 / 11.889 | 0.699 / 7.935 / 8.169 | 9.769 → 0.673 |
| 5,000 | 800% | 1.790 / 5.228 / 5.628 | 0.191 / 2.345 / 4.080 | 1.775 → 0.186 |
| 10,000 | 100% | 46.691 / 58.788 / 59.731 | 1.069 / 3.094 / 7.524 | 45.165 → 0.495 |
| 10,000 | 200% | 17.680 / 20.178 / 21.960 | 0.588 / 2.222 / 13.520 | 17.460 → 0.495 |
| 10,000 | 400% | 12.659 / 14.350 / 14.551 | 0.807 / 9.244 / 9.551 | 12.601 → 0.775 |
| 10,000 | 800% | 2.677 / 6.059 / 6.751 | 0.232 / 2.408 / 5.280 | 2.661 → 0.224 |

With 10,000 objects the final frame contained 47,548 → 50,087 vertices at
100%, and 1,714 → 1,797 at 800%. The reduction came from less paint
preparation and more reuse despite the slight increase in those frame payloads.
Occasional peaks remain when translucent overscan must be rebuilt.

The 1,440-frame width-60 drawing fixture changed from 0.253 / 0.650 / 1.120 ms
to 0.056 / 0.098 / 0.317 ms. Peak visible mesh payload fell from 515,104 to
400,932 bytes. The long highlighter changed from 0.915 / 1.702 / 4.216 ms to
0.903 / 1.660 / 4.644 ms. These are single paired CPU runs.

Formatting, strict Clippy, 387 passing tests with 17 ignored, native release,
WASM compilation and Trunk release passed. Native startup ran for eight
seconds with disposable preferences. The mesh diagnostic was inspected.
Interactive pen and drag acceptance on the desktop and browser remains open.

### Highlighter-heavy Whiteboard profile

Run `cargo test --locked --release highlighter_pan_profile -- --ignored --nocapture`.
It pans the same 1,100×680 viewport at 100%, 200%, 400%, and 800% over six
scenes. The scenes contain 1,000 opaque strokes, 1,000 distributed markers,
1,000 concentrated markers, 5,000 distributed markers, 5,000 offscreen
markers, and 1,000 mixed objects with ink, shapes, text, equations and coordinate
systems. Strokes use a supported width of 24 and the marker opacity is 89/255.

The run separates cold-frame work from 24 measured camera steps. Paint time
includes the bounds query, preparation and mesh submission. Assembly is the
following epaint tessellation pass. Cache counts report distinct ink objects
painted during the sweep, not instantaneous visible counts. Tile changes
include both newly cached strokes and changes to the tile base transform.
Packed mesh counts estimate submission size. This profile does not time the
GPU, measure physical input latency or account for driver allocations.

For interactive review, pan away and back across several viewport margins at
800%. Include markers that cross themselves and pairs of independent markers
that cross. Compare the appearance after recoloring, rotating and undoing.

#### Local paired release result

The reference was `2a77a1b` on the open panning PR. Both binaries ran the same
fixture sequentially after compilation. These are CPU timings from one run,
not FPS targets.

| Scene | Zoom | Before mean / p95 / max (ms) | After mean / p95 / max (ms) | Tile changes before → after |
| --- | ---: | ---: | ---: | ---: |
| opaque | 100% | 1.004 / 1.471 / 1.525 | 1.299 / 1.606 / 1.922 | 0 → 0 |
| opaque | 200% | 0.133 / 0.133 / 0.494 | 0.094 / 0.119 / 0.370 | 0 → 0 |
| opaque | 400% | 0.076 / 0.156 / 0.341 | 0.053 / 0.072 / 0.222 | 0 → 0 |
| opaque | 800% | 0.025 / 0.036 / 0.100 | 0.023 / 0.034 / 0.099 | 0 → 0 |
| highlighters | 100% | 1.164 / 1.008 / 10.732 | 1.365 / 1.328 / 8.740 | 10 → 0 |
| highlighters | 200% | 1.806 / 5.409 / 28.051 | 0.249 / 0.156 / 4.288 | 30 → 0 |
| highlighters | 400% | 1.860 / 14.583 / 15.682 | 0.167 / 0.077 / 3.040 | 27 → 0 |
| highlighters | 800% | 0.888 / 3.736 / 4.376 | 0.064 / 0.031 / 1.252 | 12 → 0 |
| overlap | 100% | 18.458 / 20.608 / 20.665 | 19.407 / 22.040 / 23.524 | 0 → 0 |
| overlap | 200% | 62.321 / 17.980 / 1180.804 | 21.716 / 24.081 / 28.473 | 1000 → 0 |
| overlap | 400% | 229.541 / 1718.070 / 1869.505 | 30.122 / 35.073 / 41.187 | 3000 → 0 |
| overlap | 800% | 760.095 / 3146.319 / 3204.368 | 27.070 / 30.190 / 32.930 | 6000 → 0 |
| distributed | 100% | 1.313 / 1.636 / 10.116 | 1.031 / 1.022 / 10.685 | 10 → 0 |
| distributed | 200% | 1.433 / 4.777 / 23.379 | 0.268 / 0.224 / 4.507 | 30 → 0 |
| distributed | 400% | 2.304 / 19.930 / 19.953 | 0.259 / 0.113 / 4.849 | 27 → 0 |
| distributed | 800% | 1.615 / 6.666 / 6.685 | 0.102 / 0.038 / 1.978 | 12 → 0 |
| empty | 100% | 0.008 / 0.010 / 0.010 | 0.005 / 0.005 / 0.006 | 0 → 0 |
| empty | 200% | 0.008 / 0.008 / 0.010 | 0.005 / 0.005 / 0.012 | 0 → 0 |
| empty | 400% | 0.008 / 0.010 / 0.010 | 0.005 / 0.007 / 0.008 | 0 → 0 |
| empty | 800% | 0.005 / 0.006 / 0.006 | 0.008 / 0.013 / 0.013 | 0 → 0 |
| mixed | 100% | 1.437 / 3.414 / 6.709 | 1.064 / 1.855 / 7.351 | 5 → 0 |
| mixed | 200% | 1.349 / 3.848 / 19.736 | 0.261 / 0.170 / 3.670 | 18 → 0 |
| mixed | 400% | 0.463 / 3.051 / 3.164 | 0.224 / 1.735 / 2.250 | 6 → 0 |
| mixed | 800% | 0.066 / 0.044 / 1.306 | 0.139 / 0.071 / 2.726 | 0 → 0 |

At 800% with 1,000 overlapping markers, mean paint preparation went from
704.068 to 17.717 ms and mean epaint assembly from 56.027 to 9.353 ms.
Peak vertices went from 2,125,225 to 599,000 and peak triangles from 898,059
to 597,000. The pure ink fixture remained one epaint batch. Cold entry into
this extreme scene still took 1.491 s after the change, down from 2.614 s.
The 100% overlapping control had zero rebases on both revisions and warmed
p95 rose from 20.608 to 22.040 ms. The mixed fixture had no visible ink on
its 800% camera path, so that row only represents the visible non-ink objects.

The entire six-scene process peaked at 287,656 KiB RSS before and 86,636 KiB
after. The empty viewport never created a stroke mesh or submitted a batch
on either revision. For the separate 1,440-frame active-marker workload,
CPU mean / p95 / maximum were 1.164 / 2.100 / 7.792 ms before and
1.256 / 2.464 / 6.049 ms after. Peak visible mesh payload fell from
431,208 to 375,884 bytes. GPU time and interactive drawing latency were not
measured.

Local checks passed formatting, strict Clippy, 389 tests (18 ignored),
native release, WASM compilation, and Trunk release. Native startup ran
for eight seconds. Geometry tests cover clipping compaction, one coverage
hit per independent stroke at crossings, compact cache reuse across
pans and zoom invalidation, and retention of the live tiles at release.
An interactive desktop or browser visual acceptance pass remains outstanding.

### Desktop chrome (#74)

On Linux, check restored corner transparency, all resize edges, empty-header
dragging, maximize/fullscreen, and compositor tiling on both available backends.
With more tabs than fit, drag a visible tab, activate a hidden tab through
overflow, and close a reordered dirty tab through the discard workflow. At
minimum window width, check Tools overflow plus the persistent left history
group and right Eraser, Zoom and Menu. On web, check the same tab and toolbar
interactions with embedded dialogs. Check that the Coordinate System background
swatch still exposes the existing picker and hex editor.

## Freya migration milestone 1

Run `cargo test -p xitoc-freya` for workspace invariants, persistence recovery, shortcuts, and Explorer listing tests. Follow the [workspace guide](FREYA_WORKSPACE.md) to verify the desktop interactions.
