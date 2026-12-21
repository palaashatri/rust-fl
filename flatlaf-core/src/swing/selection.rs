//! Selection of rows (`DefaultListSelectionModel`).

use std::cell::{Cell, RefCell};
use std::collections::BTreeSet;
use std::rc::Rc;

/// `ListSelectionModel` selection modes.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SelectionMode {
    Single,
    SingleInterval,
    #[default]
    MultipleInterval,
}

/// Selected indices with anchor and lead.
#[derive(Default)]
pub struct SelectionModel {
    selected: RefCell<BTreeSet<usize>>,
    anchor: Cell<Option<usize>>,
    lead: Cell<Option<usize>>,
    mode: Cell<SelectionMode>,
    listeners: RefCell<Vec<Rc<dyn Fn()>>>,
}

impl SelectionModel {
    pub fn new() -> SelectionModel {
        SelectionModel::default()
    }
    pub fn add_listener(&self, f: impl Fn() + 'static) {
        self.listeners.borrow_mut().push(Rc::new(f));
    }
    fn fire(&self) {
        let ls = self.listeners.borrow().clone();
        for l in ls {
            l();
        }
    }
    pub fn mode(&self) -> SelectionMode {
        self.mode.get()
    }
    pub fn set_mode(&self, m: SelectionMode) {
        self.mode.set(m);
        if m != SelectionMode::MultipleInterval {
            if let Some(l) = self.min() {
                self.set_interval(l, l);
            }
        }
    }
    pub fn is_selected(&self, i: usize) -> bool {
        self.selected.borrow().contains(&i)
    }
    pub fn is_empty(&self) -> bool {
        self.selected.borrow().is_empty()
    }
    pub fn len(&self) -> usize {
        self.selected.borrow().len()
    }
    pub fn min(&self) -> Option<usize> {
        self.selected.borrow().first().copied()
    }
    pub fn max(&self) -> Option<usize> {
        self.selected.borrow().last().copied()
    }
    pub fn indices(&self) -> Vec<usize> {
        self.selected.borrow().iter().copied().collect()
    }
    pub fn anchor(&self) -> Option<usize> {
        self.anchor.get()
    }
    pub fn lead(&self) -> Option<usize> {
        self.lead.get()
    }

    fn update(&self, new: BTreeSet<usize>, anchor: Option<usize>, lead: Option<usize>) {
        let changed = *self.selected.borrow() != new || self.anchor.get() != anchor || self.lead.get() != lead;
        *self.selected.borrow_mut() = new;
        self.anchor.set(anchor);
        self.lead.set(lead);
        if changed {
            self.fire();
        }
    }
    pub fn clear(&self) {
        self.update(BTreeSet::new(), self.anchor.get(), self.lead.get());
    }
    /// Selects only the given interval.
    pub fn set_interval(&self, a: usize, b: usize) {
        let a = if self.mode.get() == SelectionMode::Single { b } else { a };
        self.update((a.min(b)..=a.max(b)).collect(), Some(a), Some(b));
    }
    pub fn add_interval(&self, a: usize, b: usize) {
        if self.mode.get() != SelectionMode::MultipleInterval {
            return self.set_interval(a, b);
        }
        let mut s = self.selected.borrow().clone();
        s.extend(a.min(b)..=a.max(b));
        self.update(s, Some(a), Some(b));
    }
    pub fn remove_interval(&self, a: usize, b: usize) {
        let mut s = self.selected.borrow().clone();
        for i in a.min(b)..=a.max(b) {
            s.remove(&i);
        }
        self.update(s, Some(a), Some(b));
    }
    /// Changes the lead and extends or shrinks the interval between anchor and lead (`setLeadSelectionIndex()`).
    pub fn set_lead(&self, lead: usize) {
        let Some(anchor) = self.anchor.get() else { return self.set_interval(lead, lead) };
        if self.mode.get() == SelectionMode::Single {
            return self.set_interval(lead, lead);
        }
        let old = self.lead.get().unwrap_or(anchor);
        let mut s = self.selected.borrow().clone();
        let anchor_selected = s.contains(&anchor) || s.is_empty();
        for i in anchor.min(old)..=anchor.max(old) {
            if anchor_selected {
                s.remove(&i);
            } else {
                s.insert(i);
            }
        }
        for i in anchor.min(lead)..=anchor.max(lead) {
            if anchor_selected {
                s.insert(i);
            } else {
                s.remove(&i);
            }
        }
        self.update(s, Some(anchor), Some(lead));
    }
    /// Moves the lead without changing the selection.
    pub fn move_lead(&self, lead: usize) {
        let s = self.selected.borrow().clone();
        self.update(s, self.anchor.get(), Some(lead));
    }
    pub fn set_anchor(&self, a: usize) {
        self.anchor.set(Some(a));
    }
    pub fn toggle(&self, i: usize) {
        if self.is_selected(i) {
            self.remove_interval(i, i);
        } else {
            self.add_interval(i, i);
        }
    }
    /// Adjusts indices after `n` rows were inserted at `at`.
    pub fn insert_rows(&self, at: usize, n: usize) {
        let f = |i: usize| if i >= at { i + n } else { i };
        let s = self.selected.borrow().iter().map(|i| f(*i)).collect();
        self.update(s, self.anchor.get().map(f), self.lead.get().map(f));
    }
    /// Adjusts indices after `n` rows were removed at `at`.
    pub fn remove_rows(&self, at: usize, n: usize) {
        let f = |i: usize| if i >= at + n { Some(i - n) } else if i >= at { None } else { Some(i) };
        let s = self.selected.borrow().iter().filter_map(|i| f(*i)).collect();
        let g = |i: Option<usize>| i.map(|i| f(i).unwrap_or(at.saturating_sub(1)));
        self.update(s, g(self.anchor.get()), g(self.lead.get()));
    }

    /// Mouse selection (`BasicListUI.Handler.adjustSelection()`).
    pub fn adjust(&self, row: Option<usize>, ctrl: bool, shift: bool) {
        let Some(row) = row else {
            if !ctrl && !shift {
                self.clear();
            }
            return;
        };
        let anchor = self.anchor.get();
        let anchor_selected = anchor.map(|a| self.is_selected(a)).unwrap_or(false);
        match (ctrl, shift, anchor) {
            (true, true, Some(a)) => {
                if anchor_selected {
                    self.add_interval(a, row);
                } else {
                    self.remove_interval(a, row);
                }
            }
            (true, _, _) => self.toggle(row),
            (false, true, Some(a)) => self.set_interval(a, row),
            _ => self.set_interval(row, row),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extend_and_toggle() {
        let m = SelectionModel::new();
        m.adjust(Some(3), false, false);
        m.adjust(Some(5), false, true);
        assert_eq!(m.indices(), [3, 4, 5]);
        m.set_lead(2);
        assert_eq!(m.indices(), [2, 3]);
        m.adjust(Some(8), true, false);
        assert_eq!(m.indices(), [2, 3, 8]);
        m.insert_rows(3, 2);
        assert_eq!(m.indices(), [2, 5, 10]);
        m.remove_rows(5, 1);
        assert_eq!(m.indices(), [2, 9]);
        m.set_mode(SelectionMode::Single);
        m.add_interval(1, 4);
        assert_eq!(m.indices(), [4]);
    }
}
