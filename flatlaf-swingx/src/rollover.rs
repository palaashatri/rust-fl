//! Tracks the cell at the mouse location and clicks links in cells (`org.jdesktop.swingx.rollover`).

use std::cell::Cell;
use std::rc::Rc;

use flatlaf::ui::component::Cursor;
use flatlaf::ui::event::{Event, KeyEventKind, MouseEventKind};
use flatlaf::ui::Kind;
use flatlaf::Component;

use crate::renderer::{CellContext, ComponentProvider};

/// Row and column.
type RowColumn = (usize, usize);

#[derive(Default)]
pub(crate) struct Rollover {
    enabled: Cell<bool>,
    cell: Cell<Option<RowColumn>>,
    /// cell where the mouse button was pressed
    pressed: Cell<Option<RowColumn>>,
}

impl Rollover {
    pub fn new(enabled: bool) -> Rc<Rollover> {
        Rc::new(Rollover { enabled: Cell::new(enabled), ..Rollover::default() })
    }
    pub fn is_enabled(&self) -> bool {
        self.enabled.get()
    }
    pub fn set_enabled(&self, c: Component, enabled: bool) {
        if self.enabled.replace(enabled) && !enabled {
            self.cell.set(None);
            c.set_cursor(Cursor::Default);
            c.repaint();
        }
    }
    pub fn cell(&self) -> Option<RowColumn> {
        self.cell.get()
    }
}

/// Adds the event handler. The functions return the cell at a location, and the provider for a cell.
pub(crate) fn install(
    c: Component,
    r: Rc<Rollover>,
    cell_at: impl Fn(Component, i32, i32) -> Option<RowColumn> + 'static,
    provider: impl Fn(Component, RowColumn) -> Option<(Rc<dyn ComponentProvider>, CellContext)> + 'static,
) {
    let link = move |c: Component, cell: Option<RowColumn>| provider(c, cell?).filter(|(p, x)| p.is_clickable(&x.value));
    flatlaf::ui::add_event_handler(
        c,
        Rc::new(move |c, e| {
            if !r.enabled.get() || !c.is_enabled() {
                return false;
            }
            match e {
                Event::Mouse(m) => {
                    let cell = if m.kind == MouseEventKind::Exited { None } else { cell_at(c, m.x, m.y) };
                    if r.cell.replace(cell) != cell {
                        c.repaint();
                        let over = link(c, cell).is_some();
                        if over || c.cursor() == Cursor::Hand {
                            c.set_cursor(if over { Cursor::Hand } else { Cursor::Default });
                        }
                    }
                    match m.kind {
                        MouseEventKind::Pressed => r.pressed.set(cell.filter(|_| m.is_left())),
                        MouseEventKind::Released if m.is_left() && r.pressed.take().is_some_and(|p| Some(p) == cell) => {
                            if let Some((p, x)) = link(c, cell) {
                                p.click(&x);
                                if c.is_alive() {
                                    c.repaint();
                                }
                            }
                        }
                        _ => {}
                    }
                    false
                }
                // the space key activates the link in the cell that has the focus
                Event::Key(k) if k.kind == KeyEventKind::Pressed && k.key == "SPACE" && k.modifiers == 0 => {
                    let lead = match c.kind() {
                        Kind::Table => c.row_selection().lead().zip(c.column_selection().lead()),
                        Kind::List => c.list_selection().lead().map(|r| (r, 0)),
                        _ => None,
                    };
                    link(c, lead).is_some_and(|(p, x)| p.click(&x))
                }
                _ => false,
            }
        }),
    );
}
