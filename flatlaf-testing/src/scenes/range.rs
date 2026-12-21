use super::*;
use flatlaf::swing::constants::*;
use flatlaf::util::geom::Dimension;

pub fn sized(c: Component, w: i32, h: i32) -> Component {
    c.set_preferred_size(Some(Dimension::new(w, h)));
    c
}

pub fn add(s: &mut Scenes) {
    for o in [HORIZONTAL, VERTICAL] {
        let h = o == HORIZONTAL;
        let n = if h { "h" } else { "v" };
        let bar = |c: Component, l: i32, w: i32| if h { sized(c, l, w) } else { sized(c, w, l) };
        for v in [0, 30, 90] {
            s.put(&format!("scrollbar-{n}{v}"), bar(Component::scroll_bar(o, v, 10, 0, 100), 150, 10));
        }
        s.put(&format!("scrollbar-{n}-pref"), Component::scroll_bar(o, 0, 10, 0, 100));
        let c = Component::scroll_bar(o, 20, 30, 0, 100);
        prop(c, "JScrollBar.showButtons", true);
        let d = c.preferred_size();
        s.put(&format!("scrollbar-{n}-buttons"), sized(c, d.width + 60, d.height + 60));
        let c = Component::scroll_bar(o, 20, 30, 0, 100);
        style(c, "track:#fcc; thumb:#00f; trackArc:999; thumbArc:4; width:20; thumbInsets:1,2,3,4; trackInsets:2,4,6,8");
        s.put(&format!("scrollbar-{n}-styled"), bar(c, 150, 20));
        let c = Component::scroll_bar(o, 20, 30, 0, 100);
        c.set_enabled(false);
        prop(c, "JScrollBar.showButtons", true);
        s.put(&format!("scrollbar-{n}-disabled"), bar(c, 150, 12));
        let ticks = |c: Component, minor: bool, major: i32| {
            c.set_prop("paintTicks", true);
            c.set_prop("majorTickSpacing", major);
            if minor {
                c.set_prop("minorTickSpacing", 10);
            }
        };
        for (k, x) in ["", "-disabled", "-ticks", "-labels", "-inverted", "-focused", "-ticks-focused", "-styled", "-rtl"].into_iter().enumerate() {
            let c = Component::slider(o, 0, 100, 30);
            match k {
                1 => c.set_enabled(false),
                2 => ticks(c, true, 50),
                3 => {
                    ticks(c, true, 50);
                    c.set_prop("paintLabels", true);
                }
                4 => c.set_prop("inverted", true),
                5 => focus(c),
                6 => {
                    ticks(c, false, 20);
                    focus(c);
                }
                7 => style(c, "trackWidth:6; thumbSize:20,10; trackArc:4; thumbArc:6; thumbColor:#f00; trackValueColor:#0f0; trackColor:#00f; thumbBorderColor:#ff0; thumbBorderWidth:2; focusWidth:2"),
                8 => {
                    ticks(c, true, 50);
                    c.set_prop("paintLabels", true);
                    c.set_left_to_right(false);
                }
                _ => {}
            }
            s.put(&format!("slider-{n}{x}"), c);
        }
        for (k, x) in ["", "-string", "-indet", "-large", "-square", "-one", "-rtl", "-disabled"].into_iter().enumerate() {
            let c = Component::progress_bar(o, 0, 100);
            c.set_value(60);
            match k {
                1 => c.set_prop("stringPainted", true),
                2 => c.set_prop("indeterminate", true),
                3 => prop(c, "JProgressBar.largeHeight", true),
                4 => {
                    prop(c, "JProgressBar.square", true);
                    prop(c, "JProgressBar.largeHeight", true);
                }
                5 => {
                    c.set_value(1);
                    prop(c, "JProgressBar.largeHeight", true);
                }
                6 => {
                    c.set_prop("stringPainted", true);
                    c.set_prop("string", "Loading...");
                    c.set_left_to_right(false);
                    style(c, "arc:999");
                }
                7 => c.set_enabled(false),
                _ => {}
            }
            s.put(&format!("progress-{n}{x}"), c);
        }
        let c = Component::separator(o);
        let d = c.preferred_size();
        s.put(&format!("separator-{n}"), if h { sized(c, 50, d.height) } else { sized(c, d.width, 50) });
        s.put(&format!("separator-{n}-pref"), Component::separator(o));
    }
    s.put("popupseparator-pref", Component::new(Kind::PopupMenuSeparator));
    s.put("popupseparator", sized(Component::new(Kind::PopupMenuSeparator), 50, 9));
    s.put("toolbarseparator-pref", Component::new(Kind::ToolBarSeparator));
    s.put("toolbarseparator", sized(Component::new(Kind::ToolBarSeparator), 7, 30));
}
