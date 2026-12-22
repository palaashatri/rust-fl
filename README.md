# FlatLaf for Rust

A port of [FlatLaf](https://www.formdev.com/flatlaf/) (the flat look and feel for Java Swing) to Rust.
Based on FlatLaf 3.8, Apache License 2.0.

**Work in progress.** See the status table for what exists today.

| Upstream module / area | Crate | Status |
|---|---|---|
| Theme engine (properties, color functions, scaling, IntelliJ theme loader) | `flatlaf-core` | done, verified against upstream dumps |
| Core themes (Light, Dark, IntelliJ, Darcula, macOS Light/Dark) | `flatlaf-core` | done, verified against upstream dumps |
| Painting (`Graphics2D`, text, images), icons, component borders | `flatlaf-core` | done |
| Labels, buttons, text components, combo boxes, spinners, sliders, progress bars, scroll panes, lists, tables, trees, menus, popups, tool tips, tabbed panes | `flatlaf-core` | done, compared with images rendered by upstream |
| Split pane, tool bar, option pane, internal frame, root pane, title pane | `flatlaf-core` | done, compared with images rendered by upstream |
| File and color chooser, titled border | `flatlaf-core` | done |
| Native windows, popups, clipboard, keyboard and mouse input (replaces AWT and `flatlaf-natives`) | `flatlaf-winit` | done; run `cargo run -p flatlaf-winit --example hello` |
| SwingX / JIDE add-ons | `flatlaf-swingx`, `flatlaf-jide-oss` | UI defaults only |
| IntelliJ themes pack (46 themes) | `flatlaf-intellij-themes` | done, all UI defaults verified against upstream |
| Fonts: Inter, JetBrains Mono, Roboto, Roboto Mono | `flatlaf-fonts/*` | done |
| Extras, demo, theme editor | - | not yet ported |

## Verification

`flatlaf-testing` compares every computed UI default with the dumps that the Java
version produces (Windows, Linux and macOS variants):

```
cargo test
```
