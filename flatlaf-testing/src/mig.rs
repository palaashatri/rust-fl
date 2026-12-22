//! Lays out dummy components described in a text file with `MigLayout` and prints their bounds.
//! Used for comparison with the original layout manager.
use std::any::Any;
use std::fmt::Write;
use std::rc::Rc;

use flatlaf::swing::mig_layout::MigLayout;
use flatlaf::ui::{ComponentUI, Kind};
use flatlaf::{Component, Dimension};

struct Dummy(Dimension, Dimension, i32);
impl ComponentUI for Dummy {
    fn as_any(&self) -> &dyn Any {
        self
    }
    fn minimum_size(&self, _c: Component) -> Option<Dimension> {
        Some(self.0)
    }
    fn preferred_size(&self, _c: Component) -> Option<Dimension> {
        Some(self.1)
    }
    fn baseline(&self, _c: Component, _w: i32, h: i32) -> i32 {
        if self.2 < 0 {
            -1
        } else {
            (h - self.1.height) / 2 + self.2
        }
    }
}

/// Lays out all cases; returns preferred and minimum sizes and component bounds.
pub fn run(s: &str) -> String {
    let mut r = String::new();
    for case in s.split("----\n").filter(|c| !c.trim().is_empty()) {
        let mut lines = case.lines();
        let h: Vec<&str> = lines.next().unwrap().split('|').collect();
        let p = Component::panel(MigLayout::new(h[0], h[1], h[2]));
        for l in lines {
            let v: Vec<&str> = l.split('|').collect();
            let n: Vec<i32> = v[1].split(' ').map(|n| n.parse().unwrap()).collect();
            let c = Component::new_raw(Kind::Custom(""));
            let ui: Rc<dyn ComponentUI> = Rc::new(Dummy(Dimension::new(n[0], n[1]), Dimension::new(n[2], n[3]), n[4]));
            c.set_ui(Some(ui));
            c.set_visible(n[5] != 0);
            p.add_to(c, v[0]);
        }
        let (a, b) = (p.preferred_size(), p.minimum_size());
        writeln!(r, "# {}\npref {} {} min {} {}", h.join("|"), a.width, a.height, b.width, b.height).unwrap();
        for (w, hh) in [(0, 0), (150, 90), (-60, -20)] {
            p.set_size(a.width + w, a.height + hh);
            p.do_layout();
            for c in p.children() {
                writeln!(r, "{} {} {} {}", c.x(), c.y(), c.width(), c.height()).unwrap();
            }
            writeln!(r).unwrap();
        }
    }
    r
}
