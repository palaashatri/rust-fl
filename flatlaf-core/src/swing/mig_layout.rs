//! Grid based layout manager that understands the constraint strings of
//! [MigLayout](https://www.miglayout.com/) (BSD license), which FlatLaf supports with visual paddings.
//!
//! Supported constraints:
//!
//! - layout: `insets` (`dialog`, `panel` or up to four sizes), `hidemode`, `fill`, `fillx`, `filly`, `wrap`,
//!   `gap`, `gapx`, `gapy`, `align`, `alignx`, `aligny`, `ltr`, `rtl`, `flowx`, `flowy`, `nogrid`
//! - columns and rows: `[min:pref:max, align, grow, fill, shrink, sizegroup]` separated by gaps
//! - components: `cell`, `span`, `spanx`, `spany`, `split`, `skip`, `wrap`, `newline`, `grow`, `growx`, `growy`,
//!   `shrink`, `align`, `alignx`, `aligny`, `width`, `height`, `wmin`, `wmax`, `hmin`, `hmax`, `gap*`, `hidemode`,
//!   `sizegroup`, `west`, `east`, `north`, `south`, `push`
//!
//! ```no_run
//! use flatlaf::swing::mig_layout::MigLayout;
//! use flatlaf::Component;
//!
//! let p = Component::panel(MigLayout::new("insets dialog,hidemode 3", "[][grow,fill]", "[]para[]"));
//! p.add_to(Component::label("Name:"), "cell 0 0");
//! p.add_to(Component::text_field("", 20), "cell 1 0");
//! p.add_to(Component::button("OK"), "cell 1 1,alignx right,growx 0");
//! ```

use std::cell::RefCell;
use std::collections::BTreeMap;
use std::rc::Rc;

use crate::ui::component::{Component, Kind};
use crate::ui::LayoutManager;
use crate::util::geom::{Dimension, Insets};
use crate::util::{logging, system_info, ui_scale};

/// Client property for the insets of a component that are painted outside of its visual bounds,
/// e.g. for the focus border. If not set, it is computed from the FlatLaf border of the component.
pub const VISUAL_PADDING_PROPERTY: &str = "visualPadding";

const INF: i32 = 2_097_051;
const MIN: usize = 0;
const PREF: usize = 1;
const MAX: usize = 2;
type Sizes = [i32; 3];

/// Column index of docked components.
const DOCK: i32 = 30_000;

/// Visual padding of a component (`MigLayoutVisualPadding`).
pub fn visual_padding(c: Component) -> Insets {
    if let Some(i) = c.client_property(VISUAL_PADDING_PROPERTY).as_insets() {
        return i;
    }
    match c.kind() {
        Kind::Button | Kind::TextField | Kind::PasswordField | Kind::FormattedTextField | Kind::ComboBox | Kind::Spinner | Kind::ScrollPane => {}
        Kind::ToggleButton if c.client_property_str("JButton.buttonType").as_deref() != Some("tab") => {}
        _ => return Insets::default(),
    }
    let w = c.border().and_then(|b| b.flat_focus_width(c)).map_or(0, |w| ui_scale::scale2(w as i32));
    Insets::new(w, w, w, w)
}

//---- units ----

#[derive(Clone, Copy, Debug, PartialEq)]
enum Unit {
    Pixel(f32),
    Percent(f32),
    /// minimum, preferred or maximum size of the component or column multiplied with a factor
    Size(usize, f32),
}

/// Platform dependent sizes: grid gap, unrelated gap, paragraph gap, dialog insets, panel insets, button width
fn platform() -> [f32; 6] {
    if system_info::is_macos() {
        [7., 12., 16., 20., 16., 70.]
    } else if system_info::is_windows() {
        [7., 11., 14., 11., 7., 75.]
    } else {
        [6., 12., 18., 12., 6., 85.]
    }
}

impl Unit {
    fn parse(s: &str) -> Option<Unit> {
        let s = s.trim().trim_end_matches('!');
        let p = platform();
        let px = |v: f32| Some(Unit::Pixel(v * ui_scale::user_scale_factor()));
        match s {
            "rel" | "related" | "r" => return px(p[0]),
            "unrel" | "unrelated" | "u" => return px(p[1]),
            "para" | "paragraph" => return px(p[2]),
            "indent" | "i" => return px(p[1]),
            "button" => return px(p[5]),
            "min" | "minimum" => return Some(Unit::Size(MIN, 1.)),
            "pref" | "preferred" => return Some(Unit::Size(PREF, 1.)),
            "max" | "maximum" => return Some(Unit::Size(MAX, 1.)),
            _ => {}
        }
        if let Some((a, b)) = s.split_once('*') {
            let f: f32 = b.trim().trim_end_matches("px").parse().ok()?;
            return Some(match Unit::parse(a)? {
                Unit::Pixel(v) => Unit::Pixel(v * f),
                Unit::Percent(v) => Unit::Percent(v * f),
                Unit::Size(t, v) => Unit::Size(t, v * f),
            });
        }
        if let Some(v) = s.strip_suffix('%') {
            return v.trim().parse().ok().map(Unit::Percent);
        }
        if let Some(v) = s.strip_suffix("px") {
            return v.trim().parse().ok().map(Unit::Pixel);
        }
        px(s.trim_end_matches("lp").trim().parse().ok()?)
    }
    fn pixels(self, reference: i32, comp: Sizes) -> i32 {
        match self {
            Unit::Pixel(v) => v.round() as i32,
            Unit::Percent(p) => (p * reference as f32 * 0.01).round() as i32,
            Unit::Size(t, f) => (comp[t] as f32 * f).round() as i32,
        }
    }
}

/// `min:pref:max`
#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct Bound([Option<Unit>; 3]);

impl Bound {
    fn parse(s: &str, gap: bool) -> Option<Bound> {
        let s = s.trim();
        if s.is_empty() || s == "push" {
            return Some(Bound::default());
        }
        let parts: Vec<&str> = s.split(':').collect();
        let unit = |s: &str| if s.trim().is_empty() || s.trim() == "null" { Some(None) } else { Unit::parse(s).map(Some) };
        Some(Bound(match parts[..] {
            [a] if gap || a.ends_with('!') => [unit(a)?; 3],
            [a] => [None, unit(a)?, None],
            [a, b] => [unit(a)?, unit(b)?, None],
            [a, b, c] => [unit(a)?, unit(b)?, unit(c)?],
            _ => return None,
        }))
    }
    /// Gap sizes; `None` if not set.
    fn gap(&self, reference: i32) -> Option<Sizes> {
        let pref = self.0[PREF].or(self.0[MIN])?.pixels(reference, [0; 3]);
        let v = |i: usize, def| self.0[i].map_or(def, |u| u.pixels(reference, [0; 3]));
        Some([v(MIN, 0).min(pref), pref, v(MAX, INF)])
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Align {
    /// position in percent
    Percent(f32),
    Leading,
    Trailing,
    Baseline,
}
const CENTER: Align = Align::Percent(50.);

impl Align {
    fn parse(s: &str) -> Option<Align> {
        Some(match s {
            "left" | "top" | "al left" => Align::Percent(0.),
            "center" => CENTER,
            "right" | "bottom" => Align::Percent(100.),
            "leading" | "label" => Align::Leading,
            "trailing" => Align::Trailing,
            "baseline" | "base" => Align::Baseline,
            _ => Align::Percent(s.strip_suffix('%')?.parse().ok()?),
        })
    }
    /// Offset in the free space.
    fn offset(self, free: i32, ltr: bool) -> i32 {
        let percent = match self {
            Align::Percent(p) => p,
            Align::Leading => if ltr { 0. } else { 100. },
            Align::Trailing => if ltr { 100. } else { 0. },
            Align::Baseline => 50.,
        };
        (free as f32 * percent * 0.01).round() as i32
    }
}

/// How a column, row, gap or component is resized.
#[derive(Clone, Copy, Debug)]
struct Resize {
    grow: Option<f32>,
    shrink: Option<f32>,
}
impl Default for Resize {
    fn default() -> Self {
        Resize { grow: None, shrink: Some(100.) }
    }
}

//---- constraints ----

/// Constraints of a component in one dimension.
#[derive(Clone, Debug, Default)]
struct DimC {
    size: Bound,
    align: Option<Align>,
    resize: Resize,
    gap_before: Option<Bound>,
    gap_after: Option<Bound>,
    size_group: Option<String>,
    push: Option<f32>,
    fill: bool,
}

/// Component constraints.
#[derive(Clone, Debug)]
struct Cc {
    dims: [DimC; 2],
    cell: Option<(i32, i32)>,
    span: [i32; 2],
    split: i32,
    skip: i32,
    wrap: bool,
    newline: bool,
    hide_mode: Option<i32>,
    dock: Option<char>,
    /// flow direction in the cell
    flow_x: Option<bool>,
}

/// Layout constraints.
#[derive(Clone, Debug)]
struct Lc {
    insets: Option<[Unit; 4]>,
    hide_mode: i32,
    fill: [bool; 2],
    align: [Option<Align>; 2],
    gap: [Option<Bound>; 2],
    wrap: i32,
    ltr: Option<bool>,
    flow_x: bool,
}

fn number(s: &str) -> Option<f32> {
    s.trim().parse().ok()
}

/// Splits a constraint into keyword and arguments.
fn tokens(s: &str) -> impl Iterator<Item = (String, Vec<&str>)> {
    s.split(',').map(str::trim).filter(|s| !s.is_empty()).map(|s| {
        let mut i = s.split_whitespace();
        (i.next().unwrap_or_default().to_ascii_lowercase(), i.collect())
    })
}

fn invalid(what: &str, s: &str) {
    logging::severe(&format!("MigLayout: invalid {what} constraint '{s}'"));
}

impl Lc {
    fn parse(s: &str) -> Lc {
        let mut lc = Lc { insets: None, hide_mode: 0, fill: [false; 2], align: [None; 2], gap: [None; 2], wrap: i32::MAX, ltr: None, flow_x: true };
        for (key, args) in tokens(s) {
            let arg = args.first().copied();
            let ok = match key.as_str() {
                "insets" | "ins" => {
                    let p = platform();
                    let side = |v: f32| Some(Unit::Pixel(v * ui_scale::user_scale_factor()));
                    let v: Option<Vec<Unit>> = args
                        .iter()
                        .map(|a| match *a {
                            "dialog" => side(p[3]),
                            "panel" => side(p[4]),
                            _ => Unit::parse(a),
                        })
                        .collect();
                    // missing sides use the last value
                    lc.insets = v.filter(|v| !v.is_empty()).map(|v| std::array::from_fn(|i| v[i.min(v.len() - 1)]));
                    lc.insets.is_some()
                }
                "hidemode" => arg.and_then(number).map(|n| lc.hide_mode = n as i32).is_some(),
                "fill" => {
                    lc.fill = [true; 2];
                    true
                }
                "fillx" => {
                    lc.fill[0] = true;
                    true
                }
                "filly" => {
                    lc.fill[1] = true;
                    true
                }
                "wrap" => {
                    lc.wrap = arg.and_then(number).unwrap_or(0.) as i32;
                    true
                }
                "align" | "al" => {
                    lc.align = [arg.and_then(Align::parse), args.get(1).and_then(|a| Align::parse(a))];
                    lc.align[0].is_some()
                }
                "alignx" | "ax" => {
                    lc.align[0] = arg.and_then(Align::parse);
                    lc.align[0].is_some()
                }
                "aligny" | "ay" => {
                    lc.align[1] = arg.and_then(Align::parse);
                    lc.align[1].is_some()
                }
                "gap" => {
                    lc.gap[0] = arg.and_then(|a| Bound::parse(a, true));
                    lc.gap[1] = args.get(1).or(args.first()).and_then(|a| Bound::parse(a, true));
                    lc.gap[0].is_some()
                }
                "gapx" => {
                    lc.gap[0] = arg.and_then(|a| Bound::parse(a, true));
                    lc.gap[0].is_some()
                }
                "gapy" => {
                    lc.gap[1] = arg.and_then(|a| Bound::parse(a, true));
                    lc.gap[1].is_some()
                }
                "ltr" | "lefttoright" => {
                    lc.ltr = Some(true);
                    true
                }
                "rtl" | "righttoleft" => {
                    lc.ltr = Some(false);
                    true
                }
                "flowy" => {
                    lc.flow_x = false;
                    true
                }
                "flowx" | "nogrid" | "debug" | "nocache" => true,
                _ => false,
            };
            if !ok {
                invalid("layout", s);
            }
        }
        lc
    }
}

/// Parses column or row constraints, e.g. `[grow,fill]para[]`.
fn parse_dims(s: &str) -> Vec<DimC> {
    let mut r: Vec<DimC> = Vec::new();
    let mut rest = s.trim();
    if rest.is_empty() {
        return vec![DimC::default()];
    }
    let mut gap = None;
    while let Some(i) = rest.find('[') {
        let before = rest[..i].trim().trim_matches(',');
        if !before.is_empty() {
            gap = Bound::parse(before, true);
            if let Some(l) = r.last_mut() {
                l.gap_after = gap;
            }
        }
        let Some(j) = rest.find(']') else {
            invalid("column/row", s);
            break;
        };
        let mut d = DimC { gap_before: gap.take(), ..DimC::default() };
        for (key, args) in tokens(&rest[i + 1..j]) {
            let arg = args.first().copied();
            let weight = || Some(arg.and_then(number).unwrap_or(100.));
            match key.as_str() {
                "fill" => d.fill = true,
                "grow" | "g" | "growx" | "growy" => d.resize.grow = weight(),
                "shrink" => d.resize.shrink = weight(),
                "sizegroup" | "sg" => d.size_group = Some(arg.unwrap_or("").to_string()),
                "align" | "al" => d.align = arg.and_then(Align::parse),
                "nogrid" => {}
                k => match Align::parse(k).filter(|_| !k.ends_with('%')) {
                    Some(a) => d.align = Some(a),
                    None => match Bound::parse(k, false) {
                        Some(b) => d.size = b,
                        None => invalid("column/row", s),
                    },
                },
            }
        }
        r.push(d);
        rest = &rest[j + 1..];
    }
    let after = rest.trim();
    if !after.is_empty() {
        if let Some(l) = r.last_mut() {
            l.gap_after = Bound::parse(after, true);
        }
    }
    r
}

impl Cc {
    fn parse(s: &str) -> Cc {
        let mut cc = Cc {
            dims: Default::default(),
            cell: None,
            span: [1; 2],
            split: 1,
            skip: 0,
            wrap: false,
            newline: false,
            hide_mode: None,
            dock: None,
            flow_x: None,
        };
        for (key, args) in tokens(s) {
            let arg = args.first().copied();
            let int = |i: usize| args.get(i).copied().and_then(number).map(|n| n as i32);
            let weight = Some(arg.and_then(number).unwrap_or(100.));
            let gap = |i: usize| args.get(i).and_then(|a| Bound::parse(a, true));
            let [x, y] = &mut cc.dims;
            let key = match key.as_str() {
                "cell" => {
                    cc.cell = int(0).zip(int(1));
                    cc.span = [int(2).unwrap_or(1).max(1), int(3).unwrap_or(1).max(1)];
                    cc.cell.map(|_| ())
                }
                "span" => {
                    cc.span = [int(0).unwrap_or(DOCK), int(1).unwrap_or(1)];
                    Some(())
                }
                "spanx" | "sx" => {
                    cc.span[0] = int(0).unwrap_or(DOCK);
                    Some(())
                }
                "spany" | "sy" => {
                    cc.span[1] = int(0).unwrap_or(DOCK);
                    Some(())
                }
                "split" => {
                    cc.split = int(0).unwrap_or(i32::MAX);
                    Some(())
                }
                "skip" => {
                    cc.skip = int(0).unwrap_or(1);
                    Some(())
                }
                "wrap" => {
                    cc.wrap = true;
                    Some(())
                }
                "newline" => {
                    cc.newline = true;
                    Some(())
                }
                "hidemode" => int(0).map(|m| cc.hide_mode = Some(m)),
                "west" | "east" | "north" | "south" => {
                    cc.dock = key.chars().next();
                    Some(())
                }
                "dock" => {
                    cc.dock = arg.and_then(|a| a.chars().next());
                    Some(())
                }
                "grow" => {
                    x.resize.grow = weight;
                    y.resize.grow = Some(args.get(1).copied().and_then(number).unwrap_or(100.));
                    Some(())
                }
                "growx" => {
                    x.resize.grow = weight;
                    Some(())
                }
                "growy" => {
                    y.resize.grow = weight;
                    Some(())
                }
                "shrink" => {
                    x.resize.shrink = weight;
                    y.resize.shrink = weight;
                    Some(())
                }
                "shrinkx" => {
                    x.resize.shrink = weight;
                    Some(())
                }
                "shrinky" => {
                    y.resize.shrink = weight;
                    Some(())
                }
                "push" => {
                    x.push = weight;
                    y.push = weight;
                    Some(())
                }
                "pushx" => {
                    x.push = weight;
                    Some(())
                }
                "pushy" => {
                    y.push = weight;
                    Some(())
                }
                "align" | "al" => {
                    x.align = arg.and_then(Align::parse);
                    if let Some(a) = args.get(1) {
                        y.align = Align::parse(a);
                    }
                    x.align.map(|_| ())
                }
                "alignx" | "ax" => {
                    x.align = arg.and_then(Align::parse);
                    x.align.map(|_| ())
                }
                "aligny" | "ay" => {
                    y.align = arg.and_then(Align::parse);
                    y.align.map(|_| ())
                }
                "left" | "right" | "leading" | "trailing" => {
                    x.align = Align::parse(&key);
                    Some(())
                }
                "top" | "bottom" | "baseline" => {
                    y.align = Align::parse(&key);
                    Some(())
                }
                "center" => {
                    x.align = Some(CENTER);
                    Some(())
                }
                "width" | "w" => arg.and_then(|a| Bound::parse(a, false)).map(|b| x.size = b),
                "height" | "h" => arg.and_then(|a| Bound::parse(a, false)).map(|b| y.size = b),
                "flowx" | "flowy" => {
                    cc.flow_x = Some(key == "flowx");
                    Some(())
                }
                "wmin" => arg.and_then(Unit::parse).map(|u| x.size.0[MIN] = Some(u)),
                "wmax" => arg.and_then(Unit::parse).map(|u| x.size.0[MAX] = Some(u)),
                "hmin" => arg.and_then(Unit::parse).map(|u| y.size.0[MIN] = Some(u)),
                "hmax" => arg.and_then(Unit::parse).map(|u| y.size.0[MAX] = Some(u)),
                "gap" => {
                    x.gap_before = gap(0);
                    x.gap_after = gap(1);
                    y.gap_before = gap(2);
                    y.gap_after = gap(3);
                    x.gap_before.map(|_| ())
                }
                "gapx" => {
                    x.gap_before = gap(0);
                    x.gap_after = gap(1);
                    x.gap_before.map(|_| ())
                }
                "gapy" => {
                    y.gap_before = gap(0);
                    y.gap_after = gap(1);
                    y.gap_before.map(|_| ())
                }
                "gapleft" | "gapbefore" => gap(0).map(|g| x.gap_before = Some(g)),
                "gapright" | "gapafter" => gap(0).map(|g| x.gap_after = Some(g)),
                "gaptop" => gap(0).map(|g| y.gap_before = Some(g)),
                "gapbottom" => gap(0).map(|g| y.gap_after = Some(g)),
                "sizegroup" | "sg" => {
                    x.size_group = Some(arg.unwrap_or("").to_string());
                    y.size_group = x.size_group.clone();
                    Some(())
                }
                "sizegroupx" | "sgx" => {
                    x.size_group = Some(arg.unwrap_or("").to_string());
                    Some(())
                }
                "sizegroupy" | "sgy" => {
                    y.size_group = Some(arg.unwrap_or("").to_string());
                    Some(())
                }
                "" => Some(()),
                _ => None,
            };
            if key.is_none() {
                invalid("component", s);
            }
        }
        cc
    }
}

//---- size distribution ----

/// Limits a size to a range where a bound may be missing (maximum wins).
fn bounded(v: f32, s: &Sizes) -> Option<f32> {
    if v > s[MAX] as f32 {
        Some(s[MAX] as f32)
    } else if v < s[MIN] as f32 {
        Some(s[MIN] as f32)
    } else {
        None
    }
}

/// Distributes space to items: starts with the preferred sizes and grows or shrinks
/// the items by weight until the total size is reached or all items are at their limits.
/// `grow_default` are weights used for items without grow weight if there is still space left.
fn distribute(sizes: &[Sizes], resize: &[Option<Resize>], grow_default: Option<&[Option<f32>]>, total: i32) -> Vec<i32> {
    let mut len: Vec<f32> = sizes
        .iter()
        .map(|s| {
            let v = s[PREF] as f32;
            bounded(v, s).unwrap_or(v)
        })
        .collect();
    let mut used: f32 = len.iter().sum();
    if used.round() as i32 != total {
        let grow = (used.round() as i32) < total;
        let passes = if !grow || grow_default.is_some() { 2 } else { 1 };
        for pass in 0..passes {
            let mut weights: Vec<Option<f32>> = resize
                .iter()
                .enumerate()
                .map(|(i, r)| {
                    r.and_then(|r| {
                        if !grow {
                            r.shrink
                        } else if pass == 0 || r.grow.is_some() {
                            r.grow
                        } else {
                            grow_default.and_then(|d| d[i.min(d.len() - 1)])
                        }
                    })
                })
                .collect();
            loop {
                let sum: f32 = weights.iter().flatten().sum();
                if sum <= 0.0001 {
                    break;
                }
                let change = (total as f32 - used) / sum;
                let mut hit = false;
                for i in 0..len.len() {
                    let Some(w) = weights[i] else { continue };
                    let mut new = len[i] + change * w;
                    if let Some(b) = bounded(new, &sizes[i]) {
                        weights[i] = None;
                        hit = true;
                        new = b;
                    }
                    used += new - len[i];
                    len[i] = new;
                }
                if !hit {
                    break;
                }
            }
        }
    }
    round_sizes(&len)
}

/// Rounds sizes so that the rounding errors do not add up.
fn round_sizes(sizes: &[f32]) -> Vec<i32> {
    let mut pos = 0f32;
    sizes
        .iter()
        .map(|s| {
            let start = (pos + 0.5) as i32;
            pos += s;
            (pos + 0.5) as i32 - start
        })
        .collect()
}

fn correct(mut s: Sizes) -> Sizes {
    s[MIN] = s[MIN].min(s[MAX]);
    s[PREF] = s[PREF].max(s[MIN]).min(s[MAX]);
    s
}

//---- grid ----

struct Item {
    c: Component,
    cc: Rc<Cc>,
    /// component is hidden, but occupies a cell
    zero: bool,
    no_gaps: bool,
    /// sizes without visual padding
    sizes: [Sizes; 2],
    padding: Insets,
    /// gaps before and after for both axes
    gaps: [[Sizes; 2]; 2],
    /// visual bounds
    pos: [i32; 2],
    size: [i32; 2],
}

struct Cell {
    /// axis in which the items are arranged (specified by the first item)
    flow: usize,
    pos: [i32; 2],
    span: [i32; 2],
    items: Vec<usize>,
}

/// How the items of a group are arranged.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Arrange {
    Serial,
    Parallel,
    Baseline,
}

/// Items that are laid out together in a column or row.
struct Group {
    index: i32,
    span: i32,
    arrange: Arrange,
    items: Vec<usize>,
}

struct Grid<'a> {
    l: &'a MigLayout,
    lc: Lc,
    dims: [Vec<DimC>; 2],
    items: Vec<Item>,
    cells: Vec<Cell>,
    ltr: bool,
    /// empty row or column
    empty: [Option<i32>; 2],
    /// container size without insets of its border, used for percentages
    reference: [i32; 2],
}

const DOCK_DIM: DimC = DimC {
    size: Bound([None; 3]),
    align: None,
    resize: Resize { grow: None, shrink: Some(100.) },
    gap_before: Some(Bound([Some(Unit::Pixel(0.)); 3])),
    gap_after: Some(Bound([Some(Unit::Pixel(0.)); 3])),
    size_group: None,
    push: None,
    fill: true,
};

fn is_dock(i: i32) -> bool {
    i.abs() > DOCK / 2
}

/// Whether a component has a baseline that does not depend on its size.
fn has_baseline(c: Component) -> bool {
    if super::html::is_html(&c.text()) {
        return false;
    }
    let d = c.preferred_size();
    if c.kind() == Kind::ScrollPane {
        // baseline of a table header
        return c.scroll_part("COLUMN_HEADER").filter(|h| h.is_visible()).and_then(|h| h.child(0)).is_some_and(|v| v.baseline(d.width, d.height) >= 0);
    }
    !matches!(c.kind(), Kind::Panel | Kind::Table) && c.baseline(d.width, d.height) >= 0
}

/// Default gap between components in a cell.
fn default_gap() -> Sizes {
    let g = (platform()[0] * ui_scale::user_scale_factor()).round() as i32;
    [g, g, INF]
}

impl<'a> Grid<'a> {
    fn new(l: &'a MigLayout, p: Component, reference: [i32; 2]) -> Grid<'a> {
        let lc = Lc::parse(&l.layout.borrow());
        let dims = [parse_dims(&l.columns.borrow()), parse_dims(&l.rows.borrow())];
        let ltr = lc.ltr.unwrap_or_else(|| p.is_left_to_right());
        let mut g = Grid { l, lc, dims, items: Vec::new(), cells: Vec::new(), ltr, empty: [None; 2], reference };
        g.place(p);
        g.compute_component_sizes();
        g
    }

    /// Assigns components to cells.
    fn place(&mut self, p: Component) {
        let main = if self.lc.flow_x { 0 } else { 1 };
        let mut at = [0, 0];
        let mut docks = [-DOCK, DOCK, -DOCK, DOCK];
        let mut split_left = 0;
        let mut wrap_pending = false;
        for c in p.children() {
            let cc = Rc::new(self.l.constraints(c));
            let flow = cc.flow_x.map_or(main, |x| if x { 0 } else { 1 });
            let mode = cc.hide_mode.unwrap_or(self.lc.hide_mode);
            let hidden = !c.is_visible();
            if hidden && mode == 3 {
                continue;
            }
            let i = self.items.len();
            self.items.push(Item {
                c,
                cc: cc.clone(),
                zero: hidden && mode > 0,
                no_gaps: hidden && mode == 2,
                sizes: [[0; 3]; 2],
                padding: visual_padding(c),
                gaps: [[[0; 3]; 2]; 2],
                pos: [0; 2],
                size: [0; 2],
            });
            if let Some(d) = cc.dock {
                let (axis, k, step) = match d {
                    'w' => (0, 0, 1),
                    'e' => (0, 1, -1),
                    'n' => (1, 2, 1),
                    _ => (1, 3, -1),
                };
                // covers the area between the components that are already docked
                let mut pos = [docks[0], docks[2]];
                let mut span = [docks[1] - docks[0] + 1, docks[3] - docks[2] + 1];
                pos[axis] = docks[k];
                span[axis] = 1;
                docks[k] += step;
                self.cells.push(Cell { flow, pos, span, items: vec![i] });
                continue;
            }
            if let Some((x, y)) = cc.cell {
                match self.cells.iter_mut().find(|c| c.pos == [x, y]) {
                    Some(cell) => {
                        cell.items.push(i);
                        cell.span = [cell.span[0].max(cc.span[0]), cell.span[1].max(cc.span[1])];
                    }
                    None => self.cells.push(Cell { flow, pos: [x, y], span: cc.span, items: vec![i] }),
                }
                at = [x, y];
                at[main] += 1;
                continue;
            }
            // flow
            if split_left > 0 {
                split_left -= 1;
                if let Some(cell) = self.cells.last_mut() {
                    cell.items.push(i);
                }
                wrap_pending |= cc.wrap;
                continue;
            }
            if std::mem::take(&mut wrap_pending) || cc.newline || at[main] >= self.lc.wrap.max(1) {
                at[main] = 0;
                at[1 - main] += 1;
            }
            let mut skip = cc.skip;
            loop {
                let used = self.cells.iter().any(|c| !is_dock(c.pos[0]) && (0..2).all(|a| at[a] >= c.pos[a] && at[a] < c.pos[a] + c.span[a]));
                if used {
                    at[main] += 1;
                } else if skip > 0 {
                    skip -= 1;
                    at[main] += 1;
                } else {
                    break;
                }
                if at[main] >= self.lc.wrap.max(1) {
                    at[main] = 0;
                    at[1 - main] += 1;
                }
            }
            self.cells.push(Cell { flow, pos: at, span: cc.span, items: vec![i] });
            at[main] = at[main].saturating_add(cc.span[main]);
            split_left = cc.split - 1;
            wrap_pending = cc.wrap;
        }
        // "wrap" of last component adds an empty row
        if wrap_pending {
            self.empty[1 - main] = Some(at[1 - main] + 1);
        }
    }

    fn compute_component_sizes(&mut self) {
        let mut groups: BTreeMap<(usize, String), Sizes> = BTreeMap::new();
        for it in &mut self.items {
            let (pad, d) = (it.padding, [it.c.minimum_size(), it.c.preferred_size(), it.c.maximum_size()]);
            let max_set = it.c.with(|d| d.maximum_size.is_some());
            for a in 0..2 {
                let v = |i: usize| if a == 0 { d[i].width - pad.width() } else { d[i].height - pad.height() };
                let mut s = [v(MIN), v(PREF), if max_set { v(MAX) } else { INF }];
                let bound = it.cc.dims[a].size;
                let base = s;
                for t in 0..3 {
                    if let Some(u) = bound.0[t] {
                        s[t] = u.pixels(self.reference[a], base);
                    }
                }
                if it.zero {
                    s = [0; 3];
                }
                it.sizes[a] = correct(s);
                if let Some(g) = &it.cc.dims[a].size_group {
                    let e = groups.entry((a, g.clone())).or_insert([0; 3]);
                    for t in 0..3 {
                        e[t] = e[t].max(it.sizes[a][t]);
                    }
                }
            }
        }
        for it in &mut self.items {
            for a in 0..2 {
                if let Some(s) = it.cc.dims[a].size_group.as_ref().and_then(|g| groups.get(&(a, g.clone()))) {
                    it.sizes[a] = *s;
                }
            }
        }
        // gaps around components
        let ccs: Vec<Rc<Cc>> = self.items.iter().map(|i| i.cc.clone()).collect();
        for cell in &self.cells {
            for (k, &i) in cell.items.iter().enumerate() {
                let it = &mut self.items[i];
                if it.no_gaps {
                    continue;
                }
                for a in 0..2 {
                    let dim = &it.cc.dims[a];
                    let reference = self.reference[a];
                    // an explicit gap of a neighbor replaces the default gap
                    let neighbor = |k: Option<usize>, before: bool| {
                        let i = k.filter(|_| a == cell.flow).and_then(|k| cell.items.get(k))?;
                        let d = &ccs[*i].dims[a];
                        Some(if before { d.gap_before } else { d.gap_after }.map_or_else(default_gap, |_| [0; 3]))
                    };
                    it.gaps[a][0] = dim.gap_before.and_then(|g| g.gap(reference)).or_else(|| neighbor(k.checked_sub(1), false)).unwrap_or_default();
                    it.gaps[a][1] = dim.gap_after.and_then(|g| g.gap(reference)).or_else(|| neighbor(Some(k + 1), true)).unwrap_or_default();
                }
            }
        }
    }

    fn dim(&self, axis: usize, index: i32) -> &DimC {
        if is_dock(index) {
            &DOCK_DIM
        } else {
            &self.dims[axis][(index.max(0) as usize).min(self.dims[axis].len() - 1)]
        }
    }

    /// Alignment for a component without own alignment.
    fn default_align(&self, axis: usize, d: &DimC) -> Align {
        d.align.unwrap_or(if axis == 0 {
            Align::Leading
        } else if d.fill {
            CENTER
        } else {
            Align::Baseline
        })
    }

    fn groups(&self, axis: usize) -> Vec<Group> {
        let mut r: Vec<Group> = Vec::new();
        for cell in &self.cells {
            let (index, span) = (cell.pos[axis], cell.span[axis]);
            let dim = self.dim(axis, index);
            if axis == cell.flow {
                r.push(Group { index, span, arrange: Arrange::Serial, items: cell.items.clone() });
                continue;
            }
            // components with baseline alignment in the same row are aligned together
            let baseline = |i: usize| {
                let it = &self.items[i];
                axis == 1
                    && it.cc.dims[1].resize.grow.is_none_or(|g| g == 0.)
                    && it.cc.dims[1].align.unwrap_or(self.default_align(1, dim)) == Align::Baseline
                    && has_baseline(it.c)
            };
            let (b, other): (Vec<usize>, Vec<usize>) = cell.items.iter().partition(|&&i| baseline(i));
            for (arrange, items) in [(Arrange::Baseline, b), (Arrange::Parallel, other)] {
                if items.is_empty() {
                    continue;
                }
                match r.iter_mut().find(|g| g.arrange == arrange && arrange == Arrange::Baseline && g.index == index && g.span == span) {
                    Some(g) => g.items.extend(items),
                    None => r.push(Group { index, span, arrange, items }),
                }
            }
        }
        r
    }

    /// Baseline of the visual bounds.
    fn baseline(&self, i: usize, width: Option<i32>, height: i32) -> i32 {
        let it = &self.items[i];
        it.c.baseline(width.unwrap_or(it.sizes[0][PREF]) + it.padding.width(), height + it.padding.height()) - it.padding.top
    }

    /// Sizes and gaps in between: gap, size, gap, size, gap.
    fn serial(&self, axis: usize, items: &[usize]) -> (Vec<Sizes>, Vec<Option<Resize>>) {
        let mut sizes: Vec<Sizes> = Vec::new();
        let mut resize = Vec::new();
        let n = items.len();
        for k in 0..=n {
            let before = (k > 0).then(|| self.items[items[k - 1]].gaps[axis][1]);
            let after = (k < n).then(|| self.items[items[k]].gaps[axis][0]);
            sizes.push(match (before, after) {
                (Some(a), Some(b)) => std::array::from_fn(|t| a[t].max(b[t])),
                (a, b) => a.or(b).unwrap_or_default(),
            });
            resize.push(None);
            if k < n {
                let it = &self.items[items[k]];
                sizes.push(it.sizes[axis]);
                resize.push(Some(it.cc.dims[axis].resize));
            }
        }
        (sizes, resize)
    }

    fn group_sizes(&self, axis: usize, g: &Group) -> Sizes {
        match g.arrange {
            Arrange::Serial => {
                let (s, _) = self.serial(axis, &g.items);
                [s.iter().map(|s| s[MIN]).sum(), s.iter().map(|s| s[PREF]).sum(), INF]
            }
            Arrange::Parallel => {
                let max = |t: usize| {
                    g.items
                        .iter()
                        .map(|&i| {
                            let it = &self.items[i];
                            it.sizes[axis][t] + it.gaps[axis][0][t] + it.gaps[axis][1][t]
                        })
                        .max()
                        .unwrap_or(0)
                };
                [max(MIN), max(PREF), INF]
            }
            Arrange::Baseline => {
                let sum = |t: usize| {
                    let (above, below) = self.above_below(&g.items, t, None);
                    above + below
                };
                [sum(MIN), sum(PREF), INF]
            }
        }
    }

    fn above_below(&self, items: &[usize], t: usize, widths: Option<&[i32]>) -> (i32, i32) {
        let (mut above, mut below) = (i32::MIN, i32::MIN);
        for (k, &i) in items.iter().enumerate() {
            let it = &self.items[i];
            let h = it.sizes[1][t];
            let b = self.baseline(i, widths.map(|w| w[k]), h);
            above = above.max(b + it.gaps[1][0][t]);
            below = below.max(h - b + it.gaps[1][1][t]);
        }
        (above, below)
    }

    /// Computes rows or columns with content.
    fn flow_sizes(&self, axis: usize) -> FlowSizes {
        let groups = self.groups(axis);
        // rows/columns with constraints exist even if they are empty
        let mut indexes: Vec<i32> = (0..self.dims[axis].len() as i32).collect();
        indexes.extend(self.empty[axis].filter(|i| !indexes.contains(i)));
        for g in &groups {
            let end = g.index.saturating_add(g.span);
            if !indexes.contains(&g.index) {
                indexes.push(g.index);
            }
            // docked components also cover the insets, which are before the last (empty) row/column
            if g.span > 1 && is_dock(g.index) && !indexes.contains(&(end - 1)) {
                indexes.push(end - 1);
            }
            // rows/columns covered by spanning cells
            if g.span > 1 && !is_dock(g.index) {
                let last = if g.span >= DOCK { g.index } else { end - 1 };
                for i in g.index..=last {
                    if !indexes.contains(&i) {
                        indexes.push(i);
                    }
                }
            }
        }
        indexes.sort_unstable();
        let specs: Vec<&DimC> = indexes.iter().map(|&i| self.dim(axis, i)).collect();

        // sizes of rows or columns
        let reference = self.reference[axis];
        let mut sizes: Vec<Sizes> = Vec::new();
        for (k, &index) in indexes.iter().enumerate() {
            let mut content = [0, 0, INF];
            for g in groups.iter().filter(|g| g.index == index && g.span == 1) {
                let s = self.group_sizes(axis, g);
                for t in [MIN, PREF] {
                    content[t] = content[t].max(s[t]);
                }
            }
            let mut s = content;
            for t in 0..3 {
                if let Some(u) = specs[k].size.0[t] {
                    s[t] = u.pixels(reference, content);
                }
            }
            sizes.push(correct(s));
        }
        // size groups
        for k in 0..specs.len() {
            if let Some(g) = &specs[k].size_group {
                let mut max = [0; 3];
                for (s, _) in sizes.iter().zip(&specs).filter(|(_, d)| d.size_group.as_ref() == Some(g)) {
                    for t in 0..3 {
                        max[t] = max[t].max(s[t]);
                    }
                }
                for (s, _) in sizes.iter_mut().zip(&specs).filter(|(_, d)| d.size_group.as_ref() == Some(g)) {
                    *s = max;
                }
            }
        }

        // gaps
        let insets = self.lc.insets;
        let inset = |i: usize| insets.map_or_else(|| Unit::Pixel(platform()[4] * ui_scale::user_scale_factor()), |v| v[i]).pixels(reference, [0; 3]);
        let default = self.lc.gap[axis].and_then(|g| g.gap(reference)).unwrap_or_else(default_gap);
        let real = |k: Option<usize>| k.and_then(|k| indexes.get(k)).is_some_and(|&i| !is_dock(i));
        let n = indexes.len();
        let mut all: Vec<Sizes> = Vec::new();
        let mut resize: Vec<Option<Resize>> = Vec::new();
        for k in 0..=n {
            let edge_before = !real(k.checked_sub(1));
            let edge_after = !real(Some(k));
            let before = (!edge_before).then(|| specs[k - 1].gap_after.and_then(|g| g.gap(reference))).flatten();
            let after = (!edge_after).then(|| specs[k].gap_before.and_then(|g| g.gap(reference))).flatten();
            let gap = if edge_before && edge_after {
                [0; 3]
            } else if edge_before && after.is_none() {
                [inset(if axis == 0 { 1 } else { 0 }); 3]
            } else if edge_after && before.is_none() {
                [inset(if axis == 0 { 3 } else { 2 }); 3]
            } else {
                match (before, after) {
                    (Some(a), Some(b)) => std::array::from_fn(|t| a[t].max(b[t])),
                    (a, b) => a.or(b).unwrap_or(default),
                }
            };
            all.push(gap);
            resize.push(None);
            if k < n {
                all.push(sizes[k]);
                resize.push(Some(specs[k].resize));
            }
        }

        // weights for rows or columns if they do not grow
        let mut push: Vec<Option<f32>> = vec![self.lc.fill[axis].then_some(100.); n];
        for cell in &self.cells {
            for &i in &cell.items {
                if let (Some(w), Some(k)) = (self.items[i].cc.dims[axis].push, indexes.iter().position(|&x| x == cell.pos[axis])) {
                    push[k] = Some(push[k].unwrap_or(0.).max(w));
                }
            }
        }
        let push = push.iter().any(Option::is_some).then(|| {
            let mut v = vec![None; all.len()];
            for (k, p) in push.iter().enumerate() {
                v[k * 2 + 1] = *p;
            }
            v
        });

        let mut f = FlowSizes { groups, indexes, sizes: all, resize, push };
        self.adjust_for_spanning(axis, &mut f);
        f
    }

    /// Makes rows or columns larger if they are too small for components that span several cells.
    fn adjust_for_spanning(&self, axis: usize, f: &mut FlowSizes) {
        for k in (0..f.indexes.len()).rev() {
            for gi in 0..f.groups.len() {
                let g = &f.groups[gi];
                if g.index != f.indexes[k] || g.span == 1 {
                    continue;
                }
                let sizes = self.group_sizes(axis, g);
                let from = k * 2 + 1;
                let len = f.span_len(k, g.span);
                for t in [MIN, PREF] {
                    let mut size: i32 = f.sizes[from..from + len].iter().map(|s| s[t]).sum();
                    for eagerness in 0..4 {
                        if size >= sizes[t] {
                            break;
                        }
                        size = self.expand(axis, f, sizes[t], from, len, t, eagerness);
                    }
                }
            }
        }
    }

    fn expand(&self, axis: usize, f: &mut FlowSizes, target: i32, from: usize, len: usize, t: usize, eagerness: i32) -> i32 {
        let part: Vec<Sizes> = f.sizes[from..from + len].iter().map(|s| [s[t], s[PREF], s[MAX]]).collect();
        let resize: Vec<Option<Resize>> = (0..len)
            .map(|i| {
                if eagerness <= 1 && i % 2 == 0 {
                    // do not change rows/columns that have a size
                    let bound = self.dim(axis, f.indexes[(i + from - 1) / 2]).size.0[t];
                    if bound.is_some_and(|u| !matches!(u, Unit::Size(x, _) if x == t)) {
                        return None;
                    }
                }
                f.resize[i + from]
            })
            .collect();
        let weights: Option<Vec<Option<f32>>> = (eagerness == 1 || eagerness == 3).then(|| {
            match f.push.as_ref().filter(|_| !self.lc.fill[axis]) {
                Some(p) => p[from..from + len].to_vec(),
                None => {
                    // the last row/column grows
                    let mut v = vec![None; len];
                    if let Some(i) = (0..len).rev().step_by(2).find(|i| !is_dock(f.indexes[(i + from - 1) / 2])) {
                        v[i] = Some(100.);
                    }
                    v
                }
            }
        });
        let new = distribute(&part, &resize, weights.as_deref(), target);
        for (i, s) in new.iter().enumerate() {
            f.sizes[i + from][t] = *s;
            // keep size groups in sync
            let k = (i + from - 1) / 2;
            if i % 2 == 0 {
                if let Some(g) = &self.dim(axis, f.indexes[k]).size_group {
                    for (j, &index) in f.indexes.iter().enumerate() {
                        if self.dim(axis, index).size_group.as_ref() == Some(g) {
                            f.sizes[j * 2 + 1][t] = *s;
                        }
                    }
                }
            }
        }
        new.iter().sum()
    }

    /// Computes positions in one direction.
    fn layout_axis(&mut self, axis: usize, size: i32) {
        let f = self.flow_sizes(axis);
        let sizes = distribute(&f.sizes, &f.resize, f.push.as_deref(), size);
        let free = size - sizes.iter().sum::<i32>();
        let ltr = axis == 1 || self.ltr;
        let mut start = 0;
        if let Some(a) = self.lc.align[axis] {
            // offset from the leading edge
            start = a.offset(free, ltr);
            if !ltr {
                start = free - start;
            }
        }
        for k in 0..f.indexes.len() {
            start += sizes[k * 2];
            for g in f.groups.iter().filter(|g| g.index == f.indexes[k]) {
                let from = k * 2 + 1;
                let len = f.span_len(k, g.span);
                let group_size: i32 = sizes[from..from + len].iter().sum();
                let pos = if ltr { start } else { size - start - group_size };
                self.layout_group(axis, g, pos, group_size, ltr);
            }
            start += sizes[k * 2 + 1];
        }
    }

    fn layout_group(&mut self, axis: usize, g: &Group, start: i32, size: i32, ltr: bool) {
        let dim = self.dim(axis, g.index).clone();
        let fill = dim.fill.then_some([Some(100.)]);
        let fill = fill.as_ref().map(|f| &f[..]);
        let default = self.default_align(axis, &dim);
        match g.arrange {
            Arrange::Baseline => {
                let widths: Vec<i32> = g.items.iter().map(|&i| self.items[i].size[0]).collect();
                let (above, below) = self.above_below(&g.items, PREF, Some(&widths));
                let mut align = self.items[g.items[0]].cc.dims[1].align;
                if g.span == 1 {
                    align = align.or(Some(default));
                }
                let offset = start + above + align.map_or(0, |a| a.offset(size - above - below, true).max(0));
                for (k, &i) in g.items.iter().enumerate() {
                    let h = self.items[i].sizes[1][PREF];
                    let y = offset - self.baseline(i, Some(widths[k]), h);
                    self.items[i].pos[1] = y;
                    self.items[i].size[1] = h.min(start + size - y);
                }
            }
            Arrange::Parallel => {
                for &i in &g.items {
                    self.layout_items(axis, &[i], start, size, fill, default, ltr);
                }
            }
            Arrange::Serial => self.layout_items(axis, &g.items, start, size, fill, default, ltr),
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn layout_items(&mut self, axis: usize, items: &[usize], start: i32, size: i32, fill: Option<&[Option<f32>]>, default: Align, ltr: bool) {
        let (s, resize) = self.serial(axis, items);
        let mut new = distribute(&s, &resize, fill, size);
        let mut total: i32 = new.iter().sum();
        if fill.is_some() && total < size && items.len() > 1 {
            // gaps between components grow if the components can not
            let gaps: Vec<Option<Resize>> = (0..s.len()).map(|i| (i % 2 == 0).then_some(Resize { grow: Some(100.), shrink: None })).collect();
            let current: Vec<Sizes> = s.iter().zip(&new).map(|(s, n)| [*n, *n, s[MAX].max(*n)]).collect();
            new = distribute(&current, &gaps, None, size);
            total = new.iter().sum();
        }
        let align = self.items[items[0]].cc.dims[axis].align.unwrap_or(default);
        let free = (size - total).max(0);
        let offset = align.offset(free, ltr).clamp(0, free);
        let mut pos = start + offset;
        let order: Vec<usize> = if ltr { (0..items.len()).collect() } else { (0..items.len()).rev().collect() };
        let gaps: Vec<i32> = if ltr { new.iter().step_by(2).copied().collect() } else { new.iter().step_by(2).rev().copied().collect() };
        for (k, &o) in order.iter().enumerate() {
            pos += gaps[k];
            let it = &mut self.items[items[o]];
            it.pos[axis] = pos;
            it.size[axis] = new[o * 2 + 1];
            pos += it.size[axis];
        }
    }

    /// Adjusts preferred heights of components whose height depends on the width.
    fn update_heights(&mut self) {
        for it in &mut self.items {
            let wraps = matches!(it.c.kind(), Kind::TextArea | Kind::EditorPane | Kind::TextPane);
            if wraps && !it.zero && it.c.width() == 0 && it.c.height() == 0 {
                it.c.set_size(it.size[0] + it.padding.width(), 1);
                let h = it.c.preferred_size().height - it.padding.height();
                if it.cc.dims[1].size.0[PREF].is_none() {
                    it.sizes[1][PREF] = h;
                    it.sizes[1] = correct(it.sizes[1]);
                }
            }
        }
    }

    fn total(&self, axis: usize, t: usize) -> i32 {
        // minimum sizes may be larger than preferred sizes because of cells that span several columns
        self.flow_sizes(axis).sizes.iter().map(|s| if t == PREF { bounded(s[PREF] as f32, s).map_or(s[PREF], |v| v as i32) } else { s[t] }).sum()
    }
}

struct FlowSizes {
    groups: Vec<Group>,
    indexes: Vec<i32>,
    /// gap, size, gap, size, …, gap
    sizes: Vec<Sizes>,
    resize: Vec<Option<Resize>>,
    push: Option<Vec<Option<f32>>>,
}

impl FlowSizes {
    /// Number of entries in `sizes` that are covered by a cell.
    fn span_len(&self, k: usize, span: i32) -> usize {
        let end = self.indexes[k].saturating_add(span);
        let n = self.indexes[k..].iter().filter(|&&i| i < end).count();
        n * 2 - 1
    }
}

/// Layout manager for MigLayout constraints.
pub struct MigLayout {
    layout: RefCell<String>,
    columns: RefCell<String>,
    rows: RefCell<String>,
}

impl MigLayout {
    pub fn new(layout: &str, columns: &str, rows: &str) -> Rc<MigLayout> {
        Rc::new(MigLayout { layout: RefCell::new(layout.into()), columns: RefCell::new(columns.into()), rows: RefCell::new(rows.into()) })
    }
    pub fn layout_constraints(&self) -> String {
        self.layout.borrow().clone()
    }
    /// The container must be revalidated afterwards.
    pub fn set_layout_constraints(&self, s: &str) {
        *self.layout.borrow_mut() = s.to_string();
    }
    pub fn column_constraints(&self) -> String {
        self.columns.borrow().clone()
    }
    pub fn set_column_constraints(&self, s: &str) {
        *self.columns.borrow_mut() = s.to_string();
    }
    pub fn row_constraints(&self) -> String {
        self.rows.borrow().clone()
    }
    pub fn set_row_constraints(&self, s: &str) {
        *self.rows.borrow_mut() = s.to_string();
    }
    fn constraints(&self, c: Component) -> Cc {
        Cc::parse(c.layout_constraints().as_ref().and_then(|v| v.as_str()).unwrap_or(""))
    }
    fn size(&self, p: Component, t: usize) -> Dimension {
        let i = p.insets();
        let g = Grid::new(self, p, [(p.width() - i.width()).max(0), (p.height() - i.height()).max(0)]);
        Dimension::new(g.total(0, t) + i.width(), g.total(1, t) + i.height())
    }
}

impl LayoutManager for MigLayout {
    fn as_any(&self) -> Option<&dyn std::any::Any> {
        Some(self)
    }
    fn preferred_layout_size(&self, p: Component) -> Dimension {
        self.size(p, PREF)
    }
    fn minimum_layout_size(&self, p: Component) -> Dimension {
        self.size(p, MIN)
    }
    fn layout_container(&self, p: Component) {
        let i = p.insets();
        let size = [p.width() - i.width(), p.height() - i.height()];
        let mut g = Grid::new(self, p, size);
        g.layout_axis(0, size[0]);
        g.update_heights();
        g.layout_axis(1, size[1]);
        for it in &g.items {
            let pad = it.padding;
            it.c.set_bounds_xywh(
                i.left + it.pos[0] - pad.left,
                i.top + it.pos[1] - pad.top,
                it.size[0] + pad.width(),
                it.size[1] + pad.height(),
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::laf::themes::FlatLightLaf;
    use crate::swing::tabbed_pane::Tab;

    fn panel(layout: &str) -> Component {
        FlatLightLaf::setup();
        Component::panel(MigLayout::new(layout, "[]", "[]"))
    }

    #[test]
    fn flow_in_cell() {
        FlatLightLaf::setup();
        let p = panel("insets 0");
        let a = Component::label("a");
        let b = Component::label("b");
        p.add_to(a, "split 2, flowy");
        p.add_to(b, "gapy 0");
        let c = Component::label("c");
        p.add(c);
        p.set_size(200, 200);
        p.validate();
        assert_eq!(a.x(), b.x());
        assert_eq!(b.y(), a.y() + a.height());
        assert!(c.x() > a.x());
    }

    #[test]
    fn preferred_size_is_not_smaller_than_minimum_size() {
        let p = panel("insets 0");
        p.set_layout(Some(MigLayout::new("insets 0,gap 0", "[20,sizegroup 1][20,sizegroup 1]", "")));
        let c = Component::panel(crate::swing::layout::BorderLayout::new(0, 0));
        c.set_minimum_size(Some(Dimension::new(100, 10)));
        c.set_preferred_size(Some(Dimension::new(100, 10)));
        p.add_to(c, "cell 0 0 2 1");
        // last column grows; the other one is in the same size group
        assert_eq!(p.minimum_size().width, 160);
        assert_eq!(p.preferred_size().width, 160);
    }

    #[test]
    fn wrap_of_last_component_adds_row() {
        // gaps depend on the platform
        system_info::set_platform_override(Some(system_info::Platform::Linux));
        FlatLightLaf::setup();
        let height = |constraints: [&str; 2]| {
            let p = panel("insets 0");
            for c in constraints {
                p.add_to(Component::label("x"), c);
            }
            p.preferred_size().height
        };
        let h = Component::label("x").preferred_size().height;
        assert_eq!(height(["wrap", ""]), 2 * h + 6);
        assert_eq!(height(["wrap", "wrap"]), 2 * h + 12);
    }

    #[test]
    fn tabbed_pane_has_baseline() {
        let p = panel("insets 0");
        let (label, tabs) = (Component::label("x"), Component::tabbed_pane());
        tabs.insert_tab(0, Tab::without_component("tab"));
        p.add_to(label, "");
        p.add_to(tabs, "");
        let d = p.preferred_size();
        p.set_size(d.width, d.height);
        p.validate();
        let baseline = |c: Component| c.y() + c.baseline(c.width(), c.height());
        assert_eq!(baseline(label), baseline(tabs));
    }

    #[test]
    fn html_has_no_baseline() {
        FlatLightLaf::setup();
        assert!(has_baseline(Component::label("text")));
        assert!(!has_baseline(Component::label("<html>text")));
    }

    /// Expected sizes are those of MigLayout.
    #[test]
    fn docked_component_covers_insets() {
        let layout = |cc: &str, width, column: &str| {
            let p = Component::panel(MigLayout::new("insets 10", column, ""));
            let (d, c) = (Component::label(""), Component::label(""));
            d.set_preferred_size(Some(Dimension::new(width, 30)));
            c.set_preferred_size(Some(Dimension::new(50, 20)));
            p.add_to(d, cc);
            p.add(c);
            let s = p.preferred_size();
            p.set_size(s.width, s.height);
            p.do_layout();
            let r = |b: crate::Rectangle| [b.x, b.y, b.width, b.height];
            (s.width, s.height, r(d.bounds()), r(c.bounds()))
        };
        for column in ["[]", "[left]", "[grow]"] {
            assert_eq!(layout("north", 100, column), (100, 70, [0, 0, 100, 30], [10, 40, 50, 20]));
            assert_eq!(layout("north", 40, column), (70, 70, [0, 0, 70, 30], [10, 40, 50, 20]));
        }
        assert_eq!(layout("south", 100, "[]"), (100, 70, [0, 40, 100, 30], [10, 10, 50, 20]));
        assert_eq!(layout("west", 30, "[]"), (100, 40, [0, 0, 30, 40], [40, 10, 50, 20]));
    }

    #[test]
    fn docked_components_cover_remaining_area() {
        let layout = |docks: &[&str]| {
            let p = Component::panel(MigLayout::new("insets 10", "[]", ""));
            for d in docks {
                let l = Component::label("");
                l.set_preferred_size(Some(Dimension::new(if matches!(*d, "north" | "south") { 100 } else { 30 }, 30)));
                p.add_to(l, d);
            }
            let c = Component::label("");
            c.set_preferred_size(Some(Dimension::new(50, 20)));
            p.add(c);
            let s = p.preferred_size();
            p.set_size(s.width, s.height);
            p.do_layout();
            let bounds: Vec<String> = p.children().iter().map(|c| format!("{},{},{},{}", c.x(), c.y(), c.width(), c.height())).collect();
            format!("{},{} {}", s.width, s.height, bounds.join(" "))
        };
        assert_eq!(layout(&["north", "east"]), "100,70 0,0,100,30 70,30,30,40 10,40,50,20");
        assert_eq!(layout(&["east", "north"]), "130,70 100,0,30,70 0,0,100,30 10,40,50,20");
        assert_eq!(layout(&["west", "south"]), "130,70 0,0,30,70 30,40,100,30 40,10,50,20");
        assert_eq!(layout(&["south", "west"]), "100,70 0,40,100,30 0,0,30,40 40,10,50,20");
        assert_eq!(layout(&["north", "south", "west", "east"]), "130,100 0,0,130,30 0,70,130,30 0,30,30,40 100,30,30,40 40,40,50,20");
        assert_eq!(layout(&["west", "east", "north", "south"]), "160,100 0,0,30,100 130,0,30,100 30,0,100,30 30,70,100,30 40,40,50,20");
        assert_eq!(layout(&["north", "north"]), "100,100 0,0,100,30 0,30,100,30 10,70,50,20");
    }
}
