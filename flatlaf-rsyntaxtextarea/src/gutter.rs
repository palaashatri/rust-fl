//! Line numbers, fold indicators and icons beside the text (`Gutter` and `RTextScrollPane`).

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use flatlaf::graphics::{Graphics2D, Path2D, Shape};
use flatlaf::icons::Icon;
use flatlaf::swing::{scroll, text};
use flatlaf::ui::component::Kind;
use flatlaf::ui::timer::Timer;
use flatlaf::ui;
use flatlaf::ui::event::{Event, MouseEvent, MouseEventKind};
use flatlaf::graphics::FontMetrics;
use flatlaf::{ui_manager, Color, Component, Dimension, Font, Insets, Point};

use crate::fold::Fold;
use crate::html_util;
use crate::syntax::Position;
use crate::text_area::{default_font, RSyntaxTextArea, CODE_FOLDING_PROPERTY};

/// Width of the column with icons.
const ICON_AREA_WIDTH: i32 = 16;
/// Lines that are shown in the tooltip of a collapsed fold.
const MAX_TOOL_TIP_LINES: usize = 25;

/// An icon beside a line, which moves with the text.
#[derive(Clone)]
pub struct GutterIcon(Rc<(Position, Rc<dyn Icon>, Option<String>)>);

impl GutterIcon {
    pub fn offset(&self) -> usize {
        self.0.0.offset()
    }
    pub fn icon(&self) -> &Rc<dyn Icon> {
        &self.0.1
    }
    pub fn tool_tip(&self) -> Option<&str> {
        self.0.2.as_deref()
    }
    fn is(&self, other: &GutterIcon) -> bool {
        Rc::ptr_eq(&self.0, &other.0)
    }
}

/// When icons of expanded folds are shown.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ExpandedFoldRenderStrategy {
    Always,
    /// If the mouse is over the gutter.
    OnHover,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FoldIndicatorStyle {
    /// Boxes with a plus or minus sign, and a line that shows the size of the fold under the mouse.
    Classic,
    /// Chevrons.
    Modern,
}

/// State of a fold indicator that is painted.
pub struct FoldIconState {
    pub collapsed: bool,
    pub foreground: Color,
    pub background: Color,
}

/// Paints the icon beside the first line of a fold.
pub trait FoldIndicatorIcon {
    fn size(&self) -> (i32, i32);
    fn paint(&self, g: &mut Graphics2D, state: &FoldIconState, x: i32, y: i32);
}

/// Icon of [`FoldIndicatorStyle::Modern`].
pub struct ChevronFoldIcon;

impl FoldIndicatorIcon for ChevronFoldIcon {
    fn size(&self) -> (i32, i32) {
        (11, 11)
    }
    fn paint(&self, g: &mut Graphics2D, state: &FoldIconState, x: i32, y: i32) {
        g.with_saved(|g| {
            g.set_color(state.foreground);
            g.translate_i(x, y);
            if !state.collapsed {
                g.rotate_around(90f32.to_radians(), 5.5, 5.5);
            }
            let mut p = Path2D::new();
            p.move_to(3.0, 1.0);
            for (x, y) in [(3.0, 2.5), (6.0, 5.5), (3.0, 8.5), (3.0, 10.0), (4.5, 10.0), (9.0, 5.5), (4.5, 1.0)] {
                p.line_to(x, y);
            }
            p.close();
            g.fill(&Shape::Path(p));
        });
    }
}

/// Icon of [`FoldIndicatorStyle::Classic`].
pub struct PlusMinusFoldIcon;

impl FoldIndicatorIcon for PlusMinusFoldIcon {
    fn size(&self) -> (i32, i32) {
        (8, 8)
    }
    fn paint(&self, g: &mut Graphics2D, state: &FoldIconState, x: i32, y: i32) {
        g.set_color(state.background);
        g.fill_rect(x, y, 8, 8);
        g.set_color(state.foreground);
        g.draw_rect(x, y, 8, 8);
        g.fill_rect(x + 2, y + 4, 5, 1);
        if state.collapsed {
            g.fill_rect(x + 4, y + 2, 1, 5);
        }
    }
}

/// Converts line numbers to text. The second value is the length that the text of the given (last) line has at most.
pub type LineNumberFormatter = Rc<dyn Fn(usize) -> (String, usize)>;

pub struct GutterData {
    text_area: Component,
    line_numbers: Cell<bool>,
    fold_indicator: Cell<bool>,
    icon_area: Cell<bool>,
    line_number_color: Cell<Color>,
    current_line_number_color: Cell<Option<Color>>,
    line_number_font: RefCell<Font>,
    start_index: Cell<usize>,
    formatter: RefCell<Option<LineNumberFormatter>>,
    border_color: Cell<Color>,
    spacing: Cell<i32>,
    // fold indicator
    fold_foreground: Cell<Color>,
    armed_fold_foreground: Cell<Option<Color>>,
    fold_background: Cell<Color>,
    armed_fold_background: Cell<Option<Color>>,
    fold_icon: RefCell<Rc<dyn FoldIndicatorIcon>>,
    strategy: Cell<ExpandedFoldRenderStrategy>,
    show_fold_range: Cell<bool>,
    collapsed_tool_tips: Cell<bool>,
    alpha: Cell<f32>,
    alpha_timer: Timer,
    hovered_fold: RefCell<Option<Fold>>,
    mouse_over_fold_icon: Cell<bool>,
    // icons
    icons: RefCell<Vec<GutterIcon>>,
    bookmarking: Cell<bool>,
    bookmark_icon: RefCell<Option<Rc<dyn Icon>>>,
    active_line_range: Cell<Option<(usize, usize)>>,
    active_line_range_color: Cell<Color>,
    icon_area_inherits_background: Cell<bool>,
    drag_start: Cell<Option<usize>>,
    last_size: Cell<Dimension>,
}

flatlaf::component_type! {
    /// Shows line numbers, icons and fold indicators beside a text area.
    Gutter, GutterData
}

/// Location of the first row of a line in the text area.
struct LineBounds {
    line: usize,
    y: i32,
    row_height: i32,
    height: i32,
    ascent: i32,
}

#[derive(Clone, Copy, PartialEq)]
enum Area {
    Icons,
    LineNumbers,
    Folds,
}

impl Gutter {
    pub fn new(area: &RSyntaxTextArea) -> Gutter {
        let c = Component::new(Kind::Panel);
        let text_area = area.component();
        let g = Gutter::attach(
            c,
            GutterData {
                text_area,
                line_numbers: Cell::new(true),
                fold_indicator: Cell::new(area.is_code_folding_enabled()),
                icon_area: Cell::new(false),
                line_number_color: Cell::new(Color::GRAY),
                current_line_number_color: Cell::new(None),
                line_number_font: RefCell::new(default_font()),
                start_index: Cell::new(1),
                formatter: RefCell::default(),
                border_color: Cell::new(Color::rgb(221, 221, 221)),
                spacing: Cell::new(0),
                fold_foreground: Cell::new(Color::GRAY),
                armed_fold_foreground: Cell::new(None),
                fold_background: Cell::new(Color::WHITE),
                armed_fold_background: Cell::new(None),
                fold_icon: RefCell::new(Rc::new(ChevronFoldIcon)),
                strategy: Cell::new(ExpandedFoldRenderStrategy::OnHover),
                show_fold_range: Cell::new(false),
                collapsed_tool_tips: Cell::new(true),
                alpha: Cell::new(0.0),
                alpha_timer: Timer::new(),
                hovered_fold: RefCell::default(),
                mouse_over_fold_icon: Cell::new(false),
                icons: RefCell::default(),
                bookmarking: Cell::new(false),
                bookmark_icon: RefCell::default(),
                active_line_range: Cell::new(None),
                active_line_range_color: Cell::new(Color::rgb(51, 153, 255)),
                icon_area_inherits_background: Cell::new(false),
                drag_start: Cell::new(None),
                last_size: Cell::default(),
            },
        );
        c.set_background(area.background().or(Some(Color::WHITE)));
        c.set_size_filter(|c, _, d| match Gutter::of(c) {
            Some(g) if g.data.text_area.is_alive() => Dimension::new(g.preferred_width(), g.data.text_area.preferred_size().height),
            _ => d,
        });
        c.set_painter(|g, c| {
            if let Some((gutter, area)) = Gutter::of(c).and_then(|g| Some((g.clone(), g.text_area()?))) {
                gutter.paint(g, &area);
            }
        });
        c.set_tooltip_provider(|c, p| Gutter::of(c)?.tool_tip_at(p));
        c.set_tooltip_location_provider(|c, p| Gutter::of(c)?.tool_tip_location(p));
        ui::add_event_handler(
            c,
            Rc::new(|c, e| {
                if let (Event::Mouse(m), Some(g)) = (e, Gutter::of(c)) {
                    g.handle_mouse(m);
                }
                false
            }),
        );
        area.set_gutter(Some(c));
        area.add_active_line_range_listener(Rc::new(move |range| {
            if let Some(g) = c.is_alive().then(|| Gutter::of(c)).flatten() {
                g.data.active_line_range.set(range);
                g.repaint();
            }
        }));
        text_area.add_property_listener(Rc::new(move |_, name, _, new| {
            if let Some(g) = Gutter::of(c).filter(|_| name == CODE_FOLDING_PROPERTY && c.is_alive()) {
                g.set_fold_indicator_enabled(new.as_bool() == Some(true));
            }
        }));
        g
    }

    pub fn text_area(&self) -> Option<RSyntaxTextArea> {
        let t = self.data.text_area;
        if t.is_alive() { RSyntaxTextArea::of(t) } else { None }
    }
    /// Is invoked if text, caret or folds have changed.
    pub(crate) fn text_area_changed(&self) {
        let size = Dimension::new(self.preferred_width(), self.data.text_area.preferred_size().height);
        if self.data.last_size.replace(size) != size {
            self.revalidate();
        }
        self.repaint();
    }
    fn layout_changed(&self) {
        self.revalidate();
        self.repaint();
        if let Some(sp) = self.data.text_area.parent().and_then(|v| v.parent()).and_then(TextScrollPane::of) {
            sp.update_gutter();
        }
    }

    //---- line numbers ----

    pub fn are_line_numbers_enabled(&self) -> bool {
        self.data.line_numbers.get()
    }
    pub fn set_line_numbers_enabled(&self, enabled: bool) {
        self.data.line_numbers.set(enabled);
        self.layout_changed();
    }
    pub fn line_number_color(&self) -> Color {
        self.data.line_number_color.get()
    }
    pub fn set_line_number_color(&self, color: Color) {
        self.data.line_number_color.set(color);
        self.repaint();
    }
    pub fn current_line_number_color(&self) -> Option<Color> {
        self.data.current_line_number_color.get()
    }
    pub fn set_current_line_number_color(&self, color: Option<Color>) {
        self.data.current_line_number_color.set(color);
        self.repaint();
    }
    pub fn line_number_font(&self) -> Font {
        self.data.line_number_font.borrow().clone()
    }
    pub fn set_line_number_font(&self, font: Font) {
        *self.data.line_number_font.borrow_mut() = font;
        self.layout_changed();
    }
    /// Number of the first line.
    pub fn line_numbering_start_index(&self) -> usize {
        self.data.start_index.get()
    }
    pub fn set_line_numbering_start_index(&self, index: usize) {
        self.data.start_index.set(index);
        self.layout_changed();
    }
    pub fn set_line_number_formatter(&self, formatter: Option<LineNumberFormatter>) {
        *self.data.formatter.borrow_mut() = formatter;
        self.layout_changed();
    }
    fn format(&self, number: usize) -> (String, usize) {
        if let Some(f) = &*self.data.formatter.borrow() {
            return f(number);
        }
        let s = number.to_string();
        let len = s.len();
        (s, len)
    }

    //---- fold indicator ----

    pub fn is_fold_indicator_enabled(&self) -> bool {
        self.data.fold_indicator.get()
    }
    pub fn set_fold_indicator_enabled(&self, enabled: bool) {
        self.data.fold_indicator.set(enabled);
        self.layout_changed();
    }
    pub fn fold_indicator_foreground(&self) -> Color {
        self.data.fold_foreground.get()
    }
    pub fn set_fold_indicator_foreground(&self, color: Option<Color>) {
        self.data.fold_foreground.set(color.unwrap_or(Color::GRAY));
        self.repaint();
    }
    /// Color of the icon under the mouse.
    pub fn fold_indicator_armed_foreground(&self) -> Option<Color> {
        self.data.armed_fold_foreground.get()
    }
    pub fn set_fold_indicator_armed_foreground(&self, color: Option<Color>) {
        self.data.armed_fold_foreground.set(Some(color.unwrap_or(Color::GRAY)));
        self.repaint();
    }
    pub fn fold_background(&self) -> Color {
        self.data.fold_background.get()
    }
    pub fn set_fold_background(&self, color: Option<Color>) {
        self.data.fold_background.set(color.unwrap_or(Color::WHITE));
        self.repaint();
    }
    pub fn armed_fold_background(&self) -> Option<Color> {
        self.data.armed_fold_background.get()
    }
    pub fn set_armed_fold_background(&self, color: Option<Color>) {
        self.data.armed_fold_background.set(color);
        self.repaint();
    }
    pub fn set_fold_icon(&self, icon: Rc<dyn FoldIndicatorIcon>) {
        *self.data.fold_icon.borrow_mut() = icon;
        self.layout_changed();
    }
    pub fn set_fold_indicator_style(&self, style: FoldIndicatorStyle) {
        let classic = style == FoldIndicatorStyle::Classic;
        self.data.show_fold_range.set(classic);
        self.set_expanded_fold_render_strategy(if classic { ExpandedFoldRenderStrategy::Always } else { ExpandedFoldRenderStrategy::OnHover });
        self.set_fold_icon(if classic { Rc::new(PlusMinusFoldIcon) } else { Rc::new(ChevronFoldIcon) });
    }
    pub fn expanded_fold_render_strategy(&self) -> ExpandedFoldRenderStrategy {
        self.data.strategy.get()
    }
    pub fn set_expanded_fold_render_strategy(&self, strategy: ExpandedFoldRenderStrategy) {
        self.data.strategy.set(strategy);
        self.data.alpha_timer.stop();
        self.data.alpha.set(if strategy == ExpandedFoldRenderStrategy::Always { 1.0 } else { 0.0 });
        self.repaint();
    }
    /// Whether a line shows the size of the fold under the mouse.
    pub fn is_showing_armed_fold_range(&self) -> bool {
        self.data.show_fold_range.get()
    }
    pub fn set_showing_armed_fold_range(&self, show: bool) {
        self.data.show_fold_range.set(show);
        self.repaint();
    }
    /// Whether tooltips show the text of collapsed folds.
    pub fn is_showing_collapsed_region_tool_tips(&self) -> bool {
        self.data.collapsed_tool_tips.get()
    }
    pub fn set_showing_collapsed_region_tool_tips(&self, show: bool) {
        self.data.collapsed_tool_tips.set(show);
    }
    pub fn spacing_between_line_numbers_and_fold_indicator(&self) -> i32 {
        self.data.spacing.get()
    }
    pub fn set_spacing_between_line_numbers_and_fold_indicator(&self, spacing: i32) {
        self.data.spacing.set(spacing.max(0));
        self.layout_changed();
    }

    //---- icons ----

    pub fn is_icon_area_enabled(&self) -> bool {
        self.data.icon_area.get()
    }
    pub fn set_icon_area_enabled(&self, enabled: bool) {
        self.data.icon_area.set(enabled);
        self.layout_changed();
    }
    pub fn icon_area_inherits_gutter_background(&self) -> bool {
        self.data.icon_area_inherits_background.get()
    }
    /// Whether the icon area has the background color of this component instead of "Panel.background".
    pub fn set_icon_area_inherits_gutter_background(&self, inherits: bool) {
        self.data.icon_area_inherits_background.set(inherits);
        self.repaint();
    }
    pub fn active_line_range_color(&self) -> Color {
        self.data.active_line_range_color.get()
    }
    pub fn set_active_line_range_color(&self, color: Option<Color>) {
        self.data.active_line_range_color.set(color.unwrap_or(Color::rgb(51, 153, 255)));
        self.repaint();
    }
    /// Adds an icon beside the line that contains the offset.
    pub fn add_offset_tracking_icon(&self, offset: usize, icon: Rc<dyn Icon>, tool_tip: Option<&str>) -> Option<GutterIcon> {
        let area = self.text_area().filter(|a| offset <= a.doc().len())?;
        let i = GutterIcon(Rc::new((area.create_position(offset), icon, tool_tip.map(Into::into))));
        let mut icons = self.data.icons.borrow_mut();
        let index = icons.partition_point(|i| i.offset() < offset);
        icons.insert(index, i.clone());
        self.repaint();
        Some(i)
    }
    pub fn add_line_tracking_icon(&self, line: usize, icon: Rc<dyn Icon>, tool_tip: Option<&str>) -> Option<GutterIcon> {
        let area = self.text_area().filter(|a| line < a.line_count())?;
        self.add_offset_tracking_icon(area.line_range(line).start, icon, tool_tip)
    }
    pub fn remove_tracking_icon(&self, icon: &GutterIcon) {
        self.data.icons.borrow_mut().retain(|i| !i.is(icon));
        self.repaint();
    }
    pub fn remove_all_tracking_icons(&self) {
        self.data.icons.borrow_mut().clear();
        self.repaint();
    }
    /// Icons of a line.
    pub fn tracking_icons(&self, line: usize) -> Vec<GutterIcon> {
        let Some(range) = self.text_area().filter(|a| line < a.line_count()).map(|a| a.line_range(line)) else { return Vec::new() };
        self.data.icons.borrow().iter().filter(|i| (range.start..=range.end).contains(&i.offset())).cloned().collect()
    }
    pub fn is_bookmarking_enabled(&self) -> bool {
        self.data.bookmarking.get()
    }
    /// Whether lines can be marked by a click. Needs an icon, see [`Gutter::set_bookmark_icon`].
    pub fn set_bookmarking_enabled(&self, enabled: bool) {
        self.data.bookmarking.set(enabled);
        if enabled {
            self.set_icon_area_enabled(true);
        } else {
            self.remove_bookmarks();
        }
    }
    pub fn bookmark_icon(&self) -> Option<Rc<dyn Icon>> {
        self.data.bookmark_icon.borrow().clone()
    }
    /// Sets the icon of bookmarks and removes all bookmarks.
    pub fn set_bookmark_icon(&self, icon: Option<Rc<dyn Icon>>) {
        self.remove_bookmarks();
        *self.data.bookmark_icon.borrow_mut() = icon;
    }
    fn is_bookmark(&self, i: &GutterIcon) -> bool {
        self.data.bookmark_icon.borrow().as_ref().is_some_and(|b| Rc::ptr_eq(b, i.icon()))
    }
    fn remove_bookmarks(&self) {
        self.data.icons.borrow_mut().retain(|i| !self.is_bookmark(i));
        self.repaint();
    }
    /// Bookmarks in the order of the lines.
    pub fn bookmarks(&self) -> Vec<GutterIcon> {
        self.data.icons.borrow().iter().filter(|i| self.is_bookmark(i)).cloned().collect()
    }
    /// Adds or removes a bookmark. Returns whether the line has a bookmark now.
    pub fn toggle_bookmark(&self, line: usize) -> bool {
        let Some(icon) = self.bookmark_icon().filter(|_| self.is_bookmarking_enabled()) else { return false };
        let old: Vec<GutterIcon> = self.tracking_icons(line).into_iter().filter(|i| self.is_bookmark(i)).collect();
        old.iter().for_each(|i| self.remove_tracking_icon(i));
        old.is_empty() && self.add_line_tracking_icon(line, icon, None).is_some()
    }

    //---- layout and painting ----

    pub fn border_color(&self) -> Color {
        self.data.border_color.get()
    }
    pub fn set_border_color(&self, color: Color) {
        self.data.border_color.set(color);
        self.repaint();
    }
    /// Whether no part of this component is visible.
    fn is_empty(&self) -> bool {
        !self.data.line_numbers.get() && !self.data.fold_indicator.get() && !self.data.icon_area.get()
    }
    fn right_margin(&self) -> i32 {
        if self.text_area().is_some_and(|a| a.is_code_folding_enabled()) { 0 } else { 4 }
    }
    fn width_of(&self, area: Area) -> i32 {
        let d = &self.data;
        match area {
            Area::Icons if d.icon_area.get() => ICON_AREA_WIDTH,
            Area::LineNumbers if d.line_numbers.get() => {
                let last = self.text_area().map_or(1, |a| a.line_count()) + d.start_index.get().max(1) - 1;
                let digits = self.format(last).1.max(2) as i32;
                self.right_margin() + FontMetrics::new(&d.line_number_font.borrow()).char_width('9') * digits + 3
            }
            Area::Folds if d.fold_indicator.get() => d.fold_icon.borrow().size().0 + 4 + d.spacing.get(),
            _ => 0,
        }
    }
    fn preferred_width(&self) -> i32 {
        1 + self.width_of(Area::Icons) + self.width_of(Area::LineNumbers) + self.width_of(Area::Folds)
    }
    /// Location and width of an area.
    fn area(&self, area: Area) -> (i32, i32) {
        let (icons, folds) = (self.width_of(Area::Icons), self.width_of(Area::Folds));
        let (x, w) = match area {
            Area::Icons => (0, icons),
            Area::LineNumbers => (icons, self.width() - 1 - icons - folds),
            Area::Folds => (self.width() - 1 - folds, folds),
        };
        (if self.is_left_to_right() { x } else { self.width() - x - w }, w)
    }
    fn area_at(&self, x: i32) -> Option<Area> {
        [Area::Icons, Area::LineNumbers, Area::Folds].into_iter().find(|a| {
            let (ax, w) = self.area(*a);
            x >= ax && x < ax + w
        })
    }
    /// Lines that are visible between two y coordinates.
    fn lines(&self, area: &RSyntaxTextArea, y1: i32, y2: i32) -> Vec<LineBounds> {
        let (l, o) = text::view(area.component());
        let mut lines: Vec<LineBounds> = Vec::new();
        // start at the first row of the line
        let mut first = l.rows.partition_point(|r| o.y + r.y + r.height <= y1).min(l.rows.len() - 1);
        while first > 0 && l.rows[first - 1].line == l.rows[first].line {
            first -= 1;
        }
        for r in &l.rows[first..] {
            match lines.last_mut() {
                Some(b) if b.line == r.line => b.height += r.height,
                _ if o.y + r.y >= y2 => break,
                _ => lines.push(LineBounds { line: r.line, y: o.y + r.y, row_height: r.height, height: r.height, ascent: r.ascent }),
            }
        }
        lines
    }

    fn paint(&self, g: &mut Graphics2D, area: &RSyntaxTextArea) {
        let clip = g.clip_bounds().unwrap_or(self.local_bounds());
        if let Some(bg) = self.background() {
            g.set_color(bg);
            g.fill_rect(clip.x, clip.y, clip.width, clip.height);
        }
        let lines = self.lines(area, clip.y, clip.y + clip.height);
        if self.data.icon_area.get() {
            self.paint_icons(g, area, &lines, clip.y, clip.height);
        }
        if self.data.line_numbers.get() {
            self.paint_line_numbers(g, area, &lines);
        }
        if self.data.fold_indicator.get() && area.is_code_folding_enabled() {
            self.paint_folds(g, area, &lines);
        }
        g.set_color(self.data.border_color.get());
        g.fill_rect(if self.is_left_to_right() { self.width() - 1 } else { 0 }, clip.y, 1, clip.height);
    }
    fn paint_line_numbers(&self, g: &mut Graphics2D, area: &RSyntaxTextArea, lines: &[LineBounds]) {
        let font = self.line_number_font();
        let fm = FontMetrics::new(&font);
        g.set_font(&font);
        let (x, w) = self.area(Area::LineNumbers);
        let current = area.caret_line_number();
        for l in lines {
            let s = self.format(l.line + self.data.start_index.get()).0;
            let color = self.data.current_line_number_color.get().filter(|_| l.line == current);
            g.set_color(color.unwrap_or(self.data.line_number_color.get()));
            let x = if self.is_left_to_right() { x + w - self.right_margin() - fm.string_width(&s) } else { x + self.right_margin() };
            g.draw_string(&s, x as f32, (l.y + l.ascent) as f32);
        }
    }
    fn paint_folds(&self, g: &mut Graphics2D, area: &RSyntaxTextArea, lines: &[LineBounds]) {
        let d = &self.data;
        let (x, w) = self.area(Area::Folds);
        let icon = d.fold_icon.borrow().clone();
        let (iw, ih) = icon.size();
        let folds = area.fold_manager();
        let hovered = d.hovered_fold.borrow().clone();
        for l in lines {
            // line that shows the size of the fold
            if let Some(f) = hovered.as_ref().filter(|f| d.show_fold_range.get() && !f.is_collapsed() && f.contains_or_starts_on_line(l.line)) {
                g.set_color(d.fold_foreground.get());
                let x = x + w / 2;
                if l.line == f.start_line() {
                    g.fill_rect(x, l.y + l.row_height / 2, 1, l.height - l.row_height / 2);
                } else if l.line == f.end_line() {
                    let height = l.height - l.row_height / 2;
                    g.fill_rect(x, l.y, 1, height);
                    g.fill_rect(x, l.y + height, w - w / 2 - 1, 1);
                } else {
                    g.fill_rect(x, l.y, 1, l.height);
                }
            }
            let Some(f) = folds.fold_for_line(l.line) else { continue };
            let collapsed = f.is_collapsed();
            let armed = d.mouse_over_fold_icon.get() && hovered.as_ref() == Some(&f);
            let state = FoldIconState {
                collapsed,
                foreground: d.armed_fold_foreground.get().filter(|_| armed).unwrap_or(d.fold_foreground.get()),
                background: d.armed_fold_background.get().filter(|_| armed).unwrap_or(d.fold_background.get()),
            };
            let (x, y) = (x + (w - iw) / 2, l.y + (l.row_height - ih) / 2);
            g.with_saved(|g| {
                if !collapsed {
                    g.set_alpha(d.alpha.get());
                }
                if collapsed || d.alpha.get() > 0.0 {
                    icon.paint(g, &state, x, y);
                }
            });
        }
    }
    fn paint_icons(&self, g: &mut Graphics2D, area: &RSyntaxTextArea, lines: &[LineBounds], clip_y: i32, clip_height: i32) {
        let (x, w) = self.area(Area::Icons);
        if !self.data.icon_area_inherits_background.get() {
            g.set_color(ui_manager::get_color("Panel.background").unwrap_or(Color::WHITE));
            g.fill_rect(x, clip_y, w, clip_height);
        }
        // hatched area beside active lines
        if let Some((first, last)) = self.data.active_line_range.get() {
            if let Some(y1) = area.y_for_line(first) {
                let y2 = area.y_for_line(last.min(area.line_count() - 1)).unwrap_or(y1) + area.line_height() - 1;
                g.with_saved(|g| {
                    g.clip_rect_i(x, y1, w, y2 - y1 + 1);
                    g.set_color(self.data.active_line_range_color.get());
                    // begin above the clip bounds, but at a line of the pattern
                    let from = (clip_y - w - y1).max(-w).div_euclid(2) * 2 + y1;
                    for y in (from..=y2.min(clip_y + clip_height)).step_by(2) {
                        g.draw_line(x, y, x + w, y + w);
                    }
                    g.fill_rect(x, y1, w, 1);
                    g.fill_rect(x, y2, w, 1);
                });
            }
        }
        for l in lines {
            if let Some(i) = self.tracking_icons(l.line).last() {
                i.icon().paint_icon(Some(self.component()), g, x, l.y + (l.row_height - i.icon().icon_height()) / 2);
            }
        }
    }

    //---- mouse ----

    fn line_at(&self, area: &RSyntaxTextArea, y: i32) -> usize {
        area.line_of_offset(area.view_to_model(0, y))
    }
    fn handle_mouse(&self, m: &MouseEvent) {
        let (Some(area), d) = (self.text_area(), &self.data) else { return };
        match (m.kind, self.area_at(m.x)) {
            (MouseEventKind::Entered, _) => self.set_armed(true),
            (MouseEventKind::Exited, _) => {
                self.set_armed(false);
                d.hovered_fold.take();
                d.mouse_over_fold_icon.set(false);
                self.repaint();
            }
            (MouseEventKind::Moved, a) => {
                let (mut over_icon, mut fold) = (false, None);
                if a == Some(Area::Folds) && area.is_code_folding_enabled() {
                    fold = area.fold_manager().fold_for_line(self.line_at(&area, m.y));
                    over_icon = fold.is_some();
                    fold = fold.or_else(|| area.fold_manager().deepest_open_fold_containing(area.view_to_model(0, m.y)));
                }
                let changed = d.mouse_over_fold_icon.replace(over_icon) != over_icon;
                if d.hovered_fold.replace(fold.clone()) != fold || changed {
                    self.repaint();
                }
            }
            (MouseEventKind::Pressed, Some(Area::Icons)) => {
                self.toggle_bookmark(self.line_at(&area, m.y));
            }
            (MouseEventKind::Pressed, Some(Area::LineNumbers)) if m.is_left() => {
                let offset = area.view_to_model(0, m.y);
                area.set_caret_position(offset);
                d.drag_start.set(Some(offset));
            }
            (MouseEventKind::Dragged, _) => {
                if let Some(start) = d.drag_start.get() {
                    area.set_caret_position(start);
                    area.move_caret_position(area.view_to_model(0, m.y));
                }
            }
            (MouseEventKind::Released, _) => d.drag_start.set(None),
            (MouseEventKind::Clicked, Some(Area::Folds)) => {
                if let Some(f) = area.fold_manager().fold_for_line(self.line_at(&area, m.y)) {
                    f.toggle_collapsed();
                }
            }
            _ => {}
        }
    }
    /// Shows or hides icons of expanded folds.
    fn set_armed(&self, armed: bool) {
        if self.data.strategy.get() == ExpandedFoldRenderStrategy::Always {
            return;
        }
        let c = self.component();
        let delta = if armed { 0.1 } else { -0.1 };
        self.data.alpha_timer.start(16, Some(16), move || {
            let Some(g) = c.is_alive().then(|| Gutter::of(c)).flatten() else { return };
            let alpha = (g.data.alpha.get() + delta).clamp(0.0, 1.0);
            g.data.alpha.set(alpha);
            if alpha == 0.0 || alpha == 1.0 {
                g.data.alpha_timer.stop();
            }
            g.repaint();
        });
    }
    fn tool_tip_at(&self, p: Point) -> Option<String> {
        let area = self.text_area()?;
        let line = self.line_at(&area, p.y);
        match self.area_at(p.x)? {
            Area::Icons => self.tracking_icons(line).last()?.tool_tip().map(Into::into),
            Area::Folds if self.data.collapsed_tool_tips.get() && area.is_code_folding_enabled() => {
                let f = area.fold_manager().fold_for_line(line).filter(|f| f.is_collapsed())?;
                let last = f.end_line().min(f.start_line() + MAX_TOOL_TIP_LINES).min(area.line_count() - 1);
                let mut s = String::from("<html><nobr>");
                for line in line..=last {
                    html_util::append_line(&mut s, &area, line);
                    s.push_str("<br>");
                }
                Some(s)
            }
            _ => None,
        }
    }
    /// The text in the tooltip of a collapsed fold is exactly below the text of the text area.
    fn tool_tip_location(&self, p: Point) -> Option<Point> {
        if self.area_at(p.x) != Some(Area::Folds) {
            return None;
        }
        let height = self.text_area()?.line_height();
        let insets = ui_manager::get("ToolTip.border").as_border().map_or(Insets::default(), |b| b.border_insets(self.component()));
        Some(Point::new(self.width() + self.data.text_area.insets().left - insets.left, p.y / height * height + 16))
    }
}

pub struct TextScrollPaneData {
    gutter: Gutter,
}

flatlaf::component_type! {
    /// A scroll pane that shows a [`Gutter`] beside a text area.
    TextScrollPane, TextScrollPaneData
}

impl TextScrollPane {
    pub fn new(area: &RSyntaxTextArea) -> TextScrollPane {
        TextScrollPane::with_view(area.component(), area)
    }
    /// The view may contain the text area.
    pub fn with_view(view: Component, area: &RSyntaxTextArea) -> TextScrollPane {
        let c = Component::scroll_pane(view);
        c.set_prop("verticalScrollBarPolicy", scroll::ALWAYS);
        let gutter = Gutter::new(area);
        gutter.set_line_number_font(Font::new(Font::MONOSPACED, Font::PLAIN, 12.0));
        let sp = TextScrollPane::attach(c, TextScrollPaneData { gutter });
        sp.update_gutter();
        sp
    }
    pub fn gutter(&self) -> &Gutter {
        &self.data.gutter
    }
    pub fn text_area(&self) -> Option<RSyntaxTextArea> {
        self.gutter().text_area()
    }
    pub fn set_line_numbers_enabled(&self, enabled: bool) {
        self.gutter().set_line_numbers_enabled(enabled);
        self.update_gutter();
    }
    pub fn set_fold_indicator_enabled(&self, enabled: bool) {
        self.gutter().set_fold_indicator_enabled(enabled);
        self.update_gutter();
    }
    pub fn set_icon_area_enabled(&self, enabled: bool) {
        self.gutter().set_icon_area_enabled(enabled);
        self.update_gutter();
    }
    /// Adds or removes the gutter.
    fn update_gutter(&self) {
        let visible = self.scroll_part(scroll::ROW_HEADER).is_some();
        if visible == self.gutter().is_empty() {
            self.set_header_view(scroll::ROW_HEADER, (!visible).then(|| self.gutter().component()));
        }
    }
}
