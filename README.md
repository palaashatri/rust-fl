# FlatLaf for Rust

A port of [FlatLaf](https://www.formdev.com/flatlaf/), the modern flat look and feel for Java Swing, to Rust.
It is based on FlatLaf 3.8 and has the same license (Apache License 2.0).

FlatLaf only paints Swing components. As there is no Swing in Rust, this project also contains
the parts of a Swing-like toolkit that FlatLaf needs: components, layout managers, text editing, menus,
dialogs, and windows for Linux, Windows and macOS. No Java is required.

The theme files (`*.properties` and IntelliJ `*.theme.json`), the names of all UI defaults, styles and client
properties are the same as in Java. The [FlatLaf documentation](https://www.formdev.com/flatlaf/) also applies to this port.

## Try it

```sh
cargo run --release -p flatlaf-demo           # FlatLaf Demo
cargo run --release -p flatlaf-theme-editor   # Theme Editor (optional argument: folder with theme files)
```

## Use it

The crates are not published on crates.io. Add them as git dependencies:

```toml
[dependencies]
flatlaf = { git = "https://github.com/palaashatri/rust-fl" }
flatlaf-winit = { git = "https://github.com/palaashatri/rust-fl" }
```

```rust,no_run
use flatlaf::laf::client_properties::STYLE;
use flatlaf::laf::themes::{FlatDarkLaf, FlatLightLaf};
use flatlaf::laf::{is_laf_dark, update_ui};
use flatlaf::swing::{mig_layout::MigLayout, window};
use flatlaf::Component;

fn main() {
    flatlaf_winit::run(|| {
        FlatLightLaf::setup();

        let switch = Component::button("Switch theme");
        switch.put_client_property(STYLE, "arc: 999; font: +2 bold");
        switch.on_action(|_| {
            if is_laf_dark() {
                FlatLightLaf::setup();
            } else {
                FlatDarkLaf::setup();
            }
            update_ui();
        });

        let panel = Component::panel(MigLayout::new("insets dialog", "[][grow,fill]", ""));
        panel.add(Component::label("Name:"));
        panel.add_to(Component::text_field("", 20), "wrap");
        panel.add_to(switch, "skip");

        let frame = window::frame("Hello");
        window::content_pane(frame).add(panel);
        window::set_close_operation(frame, window::CloseOperation::Exit);
        window::pack(frame);
        window::set_location_relative_to(frame, None);
        window::show(frame);
    })
    .unwrap();
}
```

An own theme is based on another theme and changes UI defaults:

```rust
use flatlaf::laf::{themes::FlatLightLaf, LookAndFeel};

let theme = FlatLightLaf::new().extend("My Theme", "com.myapp.MyTheme", "@accentColor = #f80\nButton.arc = 10");
assert!(!theme.is_dark());
```

## Crates

| Crate | Port of | Content |
|---|---|---|
| `flatlaf` (folder `flatlaf-core`) | `flatlaf-core` | theme engine, Light, Dark, IntelliJ, Darcula, macOS Light and macOS Dark themes, icons, borders, UI delegates and the components |
| `flatlaf-winit` | AWT, `flatlaf-natives` | native windows, popups, input, clipboard, native file and message dialogs, screen capture |
| `flatlaf-extras` | `flatlaf-extras` | SVG icons, animated theme change, inspectors, tri-state check box, preferences |
| `flatlaf-intellij-themes` | `flatlaf-intellij-themes` | 46 themes for IntelliJ based IDEs |
| `flatlaf-fonts-*` | `flatlaf-fonts` | Inter, JetBrains Mono, Roboto and Roboto Mono |
| `flatlaf-swingx` | `flatlaf-swingx` | SwingX components, e.g. date picker, month view, table, tree table, tree, list, search, task pane, status bar, tip of the day, gradient chooser, login pane, editor pane; painters, highlighters, renderers, layouts |
| `flatlaf-jide-oss` | `flatlaf-jide-oss` | JIDE Common Layer components, e.g. tabbed pane, split pane, split button, popup, styled label, range slider, check box tree and list, searchable, hints, folder chooser, dialogs, scroll pane; converters, comparators, ranges, groupers, validation |
| `flatlaf-rsyntaxtextarea` | [RSyntaxTextArea](https://github.com/bobbylight/RSyntaxTextArea), [AutoComplete](https://github.com/bobbylight/AutoComplete) | text area with syntax highlighting, code folding, search, macros and completions for many languages (BSD license) |
| `flatlaf-demo` | `flatlaf-demo` | demo application |
| `flatlaf-theme-editor` | `flatlaf-theme-editor` | editor for theme properties files with completion and preview |
| `flatlaf-testing` | `flatlaf-testing` | tests, test windows and tools that dump UI defaults and generate files |

Each add-on crate has examples in its documentation or its folder `examples`.

## Differences to Java

Behaves differently:

- The functions of the native libraries for Windows, macOS and Linux are part of `flatlaf-winit`, so no libraries
  have to be deployed. `flatlaf.useNativeLibrary` disables them. `flatlaf_winit::native::library` loads
  libraries of applications in the same way as FlatLaf does in Java (e.g. with `flatlaf.nativeLibraryPath`).
- Test windows that check Java features use the closest Rust feature: `FlatAWTTest` uses the components of this toolkit,
  `FlatClassLoaderTest` creates the look and feel by name, `FlatModularAppTest` brings its own themes and UI delegate.
  `FlatNetBeansTest` and `FlatGlazedListsTest` contain their own versions of the color combo box and of the
  multi-column sorting.
- The SwingX and JIDE components are written from scratch. [docs/swingx-jide-coverage.md](docs/swingx-jide-coverage.md) lists
  what replaces the classes of these libraries that have another name in Rust, what does not exist, and why.
- The theme editor has its own small text area. `flatlaf-rsyntaxtextarea` is the port of the complete library `RSyntaxTextArea`.
- If no native file dialog is available, the system file chooser shows the file chooser of FlatLaf.
- On Windows 10, the border of windows is painted by Windows, including the line at the top that FlatLaf paints itself in Java.
- On macOS, the name in the menu bar is the name of the application bundle or of the executable.
  `apple.awt.application.name` only changes the items of the application menu.
- The UI has to be created and used on one thread. Use `flatlaf_winit::ui_thread()` to run functions on it.

## Verification

- `flatlaf-testing` compares the computed UI defaults of all core themes (as on Windows, Linux and macOS)
  and of all IntelliJ themes with dumps that were created by the Java version.
- Components were compared with images that were rendered by the Java version.
  Text widths are the same as in Java, except for a few characters (e.g. "ŉ" in the system font of macOS).
  Antialiased glyphs of fonts with special hinting for grayscale (e.g. Liberation Sans) look slightly different.
- The windows were used mostly on Linux with X11. The Windows version was tried with Wine.
  On Linux, Windows and macOS, CI runs the unit tests and a smoke test (`flatlaf-winit/examples/smoke.rs`)
  that opens windows, dialogs and popups and searches for them in screenshots.
  Further examples check maximized and translucent windows and native file dialogs. On macOS, it also uses the screen menu bar.
  CI uses two versions of Windows: Server 2025 (user interface of Windows 11) and Server 2022 (Windows 10).
- On Wayland, the demo (menus, dialogs, resizing) and translucent windows were tried in sway, and maximizing in weston.
  Weston 13 crashed while restoring some of the windows, so restoring was not checked for all of them.
- Input methods are checked by CI with the Pinyin input methods of Windows, macOS and Fcitx on X11
  (`flatlaf-winit/examples/input_method.rs`), and were tried on Wayland.
- Snap layouts of Windows 11 are checked by CI (`flatlaf-winit/examples/snap_layouts.rs`).

```sh
cargo test --workspace
```

The manual test windows of the Java version are available too. Without argument, all names are printed:

```sh
cargo run -p flatlaf-testing --bin flatlaf-test FlatComponentsTest
```

The tools write UI defaults of all themes to files, show information about the desktop and update generated files:

```sh
cargo run -p flatlaf-testing --bin flatlaf-tools -- --help
```

## License

FlatLaf is copyright by FormDev Software GmbH and licensed under the [Apache License 2.0](LICENSE), as is this port.
The licenses of the bundled fonts and IntelliJ themes are in the folders of these crates.
The crate `flatlaf-rsyntaxtextarea` is a port of libraries by Robert Futrell with a [BSD license](flatlaf-rsyntaxtextarea/LICENSE.md).
