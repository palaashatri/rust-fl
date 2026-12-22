# FlatLaf for Rust

A port of [FlatLaf](https://www.formdev.com/flatlaf/) (the flat look and feel for Java Swing) to Rust.
Based on FlatLaf 3.8, Apache License 2.0.

**Work in progress.** See the status table for what exists today.

| Upstream module / area | Crate | Status |
|---|---|---|
| Theme engine (properties, color functions, scaling, IntelliJ theme loader) | `flatlaf-core` | done, verified against upstream dumps |
| Core themes (Light, Dark, IntelliJ, Darcula, macOS Light/Dark) | `flatlaf-core` | done, verified against upstream dumps |
| Painting (`Graphics2D`, text, images), icons, component borders | `flatlaf-core` | done, except title pane borders |
| Labels, buttons, text components, combo boxes, spinners, sliders, progress bars, scroll panes, lists, tables, trees, menus, popups, tool tips, tabbed panes | `flatlaf-core` | done, compared with images rendered by upstream |
| Split pane, tool bar | `flatlaf-core` | ported |
| Option pane, internal frame, file and color chooser | `flatlaf-core` | not yet ported |
| Windows, title pane | - | not yet ported |
| SwingX / JIDE add-ons | `flatlaf-swingx`, `flatlaf-jide-oss` | UI defaults only |
| IntelliJ themes pack, fonts, extras, demo, theme editor | - | not yet ported |

## Verification

`flatlaf-testing` compares every computed UI default with the dumps that the Java
version produces (Windows, Linux and macOS variants):

```
cargo test
```
