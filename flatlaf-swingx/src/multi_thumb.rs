//! Slider with multiple thumbs (`JXMultiThumbSlider`).

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use flatlaf::graphics::Graphics2D;
use flatlaf::swing::layout::BorderLayout;
use flatlaf::ui::event::{Event, MouseButton, MouseEventKind};
use flatlaf::util::ui_scale::scale;
use flatlaf::{Component, Dimension, Rectangle, Value};

/// A thumb with its value.
#[derive(Clone, Debug, PartialEq)]
pub struct Thumb<E> {
    pub position: f32,
    pub value: E,
}

/// Change of a [`MultiThumbModel`], with the index of the thumb.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ThumbDataEvent {
    Added(usize),
    Removed(usize),
    PositionChanged(usize),
    ValueChanged(usize),
}

type DataListener = Rc<dyn Fn(ThumbDataEvent)>;

/// Thumbs of a slider (`DefaultMultiThumbModel`).
pub struct MultiThumbModel<E> {
    thumbs: RefCell<Vec<Thumb<E>>>,
    min: Cell<f32>,
    max: Cell<f32>,
    listeners: RefCell<Vec<DataListener>>,
}

impl<E> Default for MultiThumbModel<E> {
    fn default() -> Self {
        MultiThumbModel { thumbs: RefCell::new(Vec::new()), min: Cell::new(0.0), max: Cell::new(1.0), listeners: RefCell::default() }
    }
}

impl<E: Clone + 'static> MultiThumbModel<E> {
    /// A model without thumbs for values from 0 to 1.
    pub fn new() -> Rc<MultiThumbModel<E>> {
        Rc::new(MultiThumbModel::default())
    }
    pub fn minimum(&self) -> f32 {
        self.min.get()
    }
    pub fn set_minimum(&self, v: f32) {
        self.min.set(v);
    }
    pub fn maximum(&self) -> f32 {
        self.max.get()
    }
    pub fn set_maximum(&self, v: f32) {
        self.max.set(v);
    }
    /// Adds a thumb and returns its index. Thumbs are not sorted.
    pub fn add(&self, position: f32, value: E) -> usize {
        let i = self.len();
        self.insert(position, value, i);
        i
    }
    pub fn insert(&self, position: f32, value: E, index: usize) {
        self.thumbs.borrow_mut().insert(index, Thumb { position, value });
        self.fire(ThumbDataEvent::Added(index));
    }
    pub fn remove(&self, index: usize) -> Thumb<E> {
        let t = self.thumbs.borrow_mut().remove(index);
        self.fire(ThumbDataEvent::Removed(index));
        t
    }
    pub fn len(&self) -> usize {
        self.thumbs.borrow().len()
    }
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
    pub fn thumb(&self, index: usize) -> Option<Thumb<E>> {
        self.thumbs.borrow().get(index).cloned()
    }
    pub fn thumbs(&self) -> Vec<Thumb<E>> {
        self.thumbs.borrow().clone()
    }
    /// Thumbs in the order of their positions.
    pub fn sorted_thumbs(&self) -> Vec<Thumb<E>> {
        let mut v = self.thumbs();
        v.sort_by(|a, b| a.position.total_cmp(&b.position));
        v
    }
    pub fn set_position(&self, index: usize, position: f32) {
        self.thumbs.borrow_mut()[index].position = position;
        self.fire(ThumbDataEvent::PositionChanged(index));
    }
    pub fn set_value(&self, index: usize, value: E) {
        self.thumbs.borrow_mut()[index].value = value;
        self.fire(ThumbDataEvent::ValueChanged(index));
    }
    pub fn on_change(&self, f: impl Fn(ThumbDataEvent) + 'static) {
        self.listeners.borrow_mut().push(Rc::new(f));
    }
    fn fire(&self, e: ThumbDataEvent) {
        let l = self.listeners.borrow().clone();
        l.iter().for_each(|f| f(e));
    }
}

/// Action of the user (`ThumbListener`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum ThumbEvent {
    Moved { index: usize, position: f32 },
    /// `None` if the mouse was pressed beside of the thumbs.
    Selected(Option<usize>),
    /// The mouse was pressed at a location of the slider.
    Pressed { x: i32, y: i32 },
}

type TrackRenderer<E> = Rc<dyn Fn(&mut Graphics2D, &JXMultiThumbSlider<E>)>;
/// Gets index of the thumb, whether it is selected and its bounds.
type ThumbRenderer<E> = Rc<dyn Fn(&mut Graphics2D, &JXMultiThumbSlider<E>, usize, bool, Rectangle)>;
type ThumbListener = Rc<dyn Fn(ThumbEvent)>;

struct Data<E: Clone + 'static> {
    model: RefCell<Rc<MultiThumbModel<E>>>,
    selected: Cell<Option<usize>>,
    dragging: Cell<bool>,
    track: RefCell<Option<TrackRenderer<E>>>,
    thumb: RefCell<Option<ThumbRenderer<E>>>,
    listeners: RefCell<Vec<ThumbListener>>,
}

/// A slider with any number of thumbs, which have values (`JXMultiThumbSlider`). It paints
/// nothing until renderers are set.
pub struct JXMultiThumbSlider<E: Clone + 'static> {
    component: Component,
    data: Rc<Data<E>>,
}

impl<E: Clone> Clone for JXMultiThumbSlider<E> {
    fn clone(&self) -> Self {
        JXMultiThumbSlider { component: self.component, data: self.data.clone() }
    }
}
impl<E: Clone> std::ops::Deref for JXMultiThumbSlider<E> {
    type Target = Component;
    fn deref(&self) -> &Component {
        &self.component
    }
}

const KEY: &str = "__flatlaf.swingx.multiThumbSlider";

impl<E: Clone + 'static> JXMultiThumbSlider<E> {
    #[allow(clippy::new_without_default)]
    pub fn new() -> JXMultiThumbSlider<E> {
        let c = Component::panel(BorderLayout::new(0, 0));
        c.set_opaque(false);
        c.set_preferred_size(Some(Dimension::new(scale(60), scale(16))));
        let data: Data<E> = Data {
            model: RefCell::new(MultiThumbModel::new()),
            selected: Cell::default(),
            dragging: Cell::default(),
            track: RefCell::default(),
            thumb: RefCell::default(),
            listeners: RefCell::default(),
        };
        let s = JXMultiThumbSlider { component: c, data: Rc::new(data) };
        c.put_client_property(KEY, Value::Object(s.data.clone()));
        s.set_model(s.model());
        c.set_painter(|g, c| {
            c.paint_ui(g);
            if let Some(s) = JXMultiThumbSlider::<E>::of(c) {
                s.paint(g);
            }
        });
        flatlaf::ui::add_event_handler(c, Rc::new(|c, e| JXMultiThumbSlider::<E>::of(c).is_some_and(|s| s.handle_event(e))));
        s
    }
    /// The slider of a component that was created by [`JXMultiThumbSlider::new`].
    pub fn of(c: Component) -> Option<JXMultiThumbSlider<E>> {
        match c.client_property(KEY) {
            Value::Object(o) => o.downcast::<Data<E>>().ok().map(|data| JXMultiThumbSlider { component: c, data }),
            _ => None,
        }
    }
    /// The underlying component.
    pub fn component(&self) -> Component {
        self.component
    }

    pub fn model(&self) -> Rc<MultiThumbModel<E>> {
        self.data.model.borrow().clone()
    }
    pub fn set_model(&self, m: Rc<MultiThumbModel<E>>) {
        let c = self.component;
        let model = Rc::downgrade(&m);
        m.on_change(move |e| {
            let Some(s) = c.is_alive().then(|| JXMultiThumbSlider::<E>::of(c)).flatten() else { return };
            // ignore models that were replaced
            if !std::ptr::eq(model.as_ptr(), Rc::as_ptr(&s.model())) {
                return;
            }
            // the same thumb remains selected
            let selected = s.selected_index();
            match e {
                ThumbDataEvent::Added(i) => s.data.selected.set(selected.map(|n| if n >= i { n + 1 } else { n })),
                ThumbDataEvent::Removed(i) if selected == Some(i) => {
                    s.data.dragging.set(false);
                    s.set_selected_index(None);
                }
                ThumbDataEvent::Removed(i) => s.data.selected.set(selected.map(|n| if n > i { n - 1 } else { n })),
                _ => {}
            }
            c.repaint();
        });
        *self.data.model.borrow_mut() = m;
        self.data.selected.set(None);
        self.component.repaint();
    }
    /// Paints the track below the thumbs.
    pub fn set_track_renderer(&self, r: impl Fn(&mut Graphics2D, &JXMultiThumbSlider<E>) + 'static) {
        *self.data.track.borrow_mut() = Some(Rc::new(r));
        self.component.repaint();
    }
    /// Paints a thumb; gets its index, whether it is selected, and its bounds.
    pub fn set_thumb_renderer(&self, r: impl Fn(&mut Graphics2D, &JXMultiThumbSlider<E>, usize, bool, Rectangle) + 'static) {
        *self.data.thumb.borrow_mut() = Some(Rc::new(r));
        self.component.repaint();
    }
    pub fn on_thumb_event(&self, f: impl Fn(ThumbEvent) + 'static) {
        self.data.listeners.borrow_mut().push(Rc::new(f));
    }
    fn fire(&self, e: ThumbEvent) {
        let l = self.data.listeners.borrow().clone();
        l.iter().for_each(|f| f(e));
    }
    pub fn selected_index(&self) -> Option<usize> {
        self.data.selected.get()
    }
    pub fn set_selected_index(&self, i: Option<usize>) {
        self.data.selected.set(i);
        self.component.repaint();
        self.fire(ThumbEvent::Selected(i));
    }

    /// Bounds of a thumb in the coordinates of the slider.
    pub fn thumb_bounds(&self, index: usize) -> Option<Rectangle> {
        let (m, size) = (self.model(), scale(10));
        let part = (m.thumb(index)?.position - m.minimum()) / (m.maximum() - m.minimum());
        Some(Rectangle::new((part * (self.component.width() - size) as f32) as i32, 0, size, size))
    }
    /// Topmost thumb at a location.
    pub fn thumb_at(&self, x: i32, y: i32) -> Option<usize> {
        (0..self.model().len()).find(|i| self.thumb_bounds(*i).is_some_and(|r| r.contains(x, y)))
    }

    fn paint(&self, g: &mut Graphics2D) {
        let track = self.data.track.borrow().clone();
        if let Some(r) = track {
            g.with_saved(|g| r(g, self));
        }
        let thumb = self.data.thumb.borrow().clone();
        let Some(r) = thumb else { return };
        for i in (0..self.model().len()).rev() {
            if let Some(b) = self.thumb_bounds(i) {
                g.with_saved(|g| r(g, self, i, self.selected_index() == Some(i), b));
            }
        }
    }
    fn handle_event(&self, e: &Event) -> bool {
        let Event::Mouse(m) = e else { return false };
        if !self.component.is_enabled() {
            return false;
        }
        match m.kind {
            MouseEventKind::Pressed if m.button == MouseButton::Left => {
                let i = self.thumb_at(m.x, m.y);
                self.data.dragging.set(i.is_some());
                self.set_selected_index(i);
                self.fire(ThumbEvent::Pressed { x: m.x, y: m.y });
                true
            }
            MouseEventKind::Dragged if self.data.dragging.get() => {
                let Some(index) = self.selected_index() else { return false };
                let (model, size) = (self.model(), scale(10));
                let part = (m.x - size / 2) as f32 / (self.component.width() - size).max(1) as f32;
                let position = model.minimum() + part.clamp(0.0, 1.0) * (model.maximum() - model.minimum());
                model.set_position(index, position);
                self.fire(ThumbEvent::Moved { index, position });
                true
            }
            MouseEventKind::Released => self.data.dragging.replace(false),
            _ => false,
        }
    }
}
