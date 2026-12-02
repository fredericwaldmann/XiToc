# Freya workspace shell

XiToc issue [#79](https://github.com/fredericwaldmann/XiToc/issues/79) introduces a separate native executable for testing the desktop shell. The existing egui application remains the default Cargo member and provides the desktop and WASM editor.

```sh
cargo run -p xitoc-freya --release
cargo test -p xitoc-freya
cargo run --bin xitoc
```

Freya 0.5.4 uses Skia. First builds may fetch the matching Skia binaries. Building Skia from source requires its platform toolchain. Run the shell in a graphical desktop session. The Linux folder picker depends on a working XDG desktop portal.

## Using the shell

- Use the Explorer to open demo tabs or choose a local directory from the rightmost menu. Expand folders to read one directory at a time. Files open as named placeholders.
- Use Split Editor Right or Down to open another view of the active document. Drag a tab onto a tab insertion position, panel center, or panel edge to move it. Resize panes at their dividers.
- Use the group chevron to reach tabs outside the visible strip or close the group. Closing the last view collapses the group.
- Wheel zooms around the pointer. Middle-button drag pans. Focus a pane by selecting a tab or clicking its canvas. The status bar follows the focused view.
- Ctrl/Command+B toggles Explorer, T opens a placeholder, W closes the active tab, and Backslash splits right. Ctrl+Tab cycles tabs on all platforms. Add Shift to Tab to cycle backwards or to Backslash to split down.
- Settings switches application appearance. Reset Workspace Layout merges groups into one, keeps open views, and restores Explorer visibility and width.

## Architecture

The shell keeps documents, view cameras and editor group IDs separate. A binary split tree owns group ordering, tabs, active views, and divider proportions. Freya's DockingArea owns tab dragging, edge targets, and previews. A DockingArea per group shares Freya's drag context. ResizableContainer provides dividers and exposes their measured proportions to the app. Theme tokens style the chrome, and Freya styles the native components. The document drawing surface uses a fixed palette.

Session JSON lives in the operating system's user config directory under the XiToc project path as `freya-workspace.json`. A background writer coalesces pending snapshots and atomically replaces the file. Startup validates references and removes missing files from the restored layout. Real files are represented by paths only.

## Verification and next milestone

Build and check both packages, run the existing WASM build, and exercise folder selection, tab drag, all edge targets, split proportions, separate camera positions and restart recovery. The shell currently offers placeholder content and disabled history commands. The next milestone can connect the existing document service in read-only mode and validate shared document identity and per-view navigation before enabling edits.

Freya and its Rust Skia bindings use MIT licenses, and Skia uses BSD-3-Clause. The folder picker uses MIT. The new preference-path, temporary-file and async-channel helpers offer MIT or Apache-2.0.

See the [Linux GUI captures](screenshots/README.md#freya-workspace-shell) for the default, collapsed, split and themed layouts.
