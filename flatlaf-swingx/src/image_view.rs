//! Viewer for images (`JXImageView`).

use std::cell::{Cell, RefCell};
use std::io::{Error, ErrorKind};
use std::path::{Path, PathBuf};
use std::rc::Rc;

use flatlaf::component_type;
use flatlaf::graphics::{Graphics2D, Image};
use flatlaf::swing::dnd::{Transfer, TransferData, TransferHandler};
use flatlaf::swing::file_chooser::FileFilter;
use flatlaf::swing::layout::BorderLayout;
use flatlaf::ui::component::ListenerKind;
use flatlaf::ui::event::{Event, MouseButton, MouseEventKind};
use flatlaf::{Color, Component};

use crate::action::Action;
use crate::error::ErrorSupport;
use crate::paint_utils::checker_paint;
use crate::paintable::{is_content_only, set_background_painter};
use crate::painter::MattePainter;
use crate::strings::text;

struct Data {
    image: RefCell<Option<Image>>,
    scale: Cell<f64>,
    /// center of the image; `None` for the center of the component
    location: Cell<Option<(f64, f64)>>,
    editable: Cell<bool>,
    drag_enabled: Cell<bool>,
    export_name: RefCell<String>,
    drag: Cell<Option<(i32, i32)>>,
    errors: ErrorSupport,
}

component_type! {
    /// Shows an image that can be moved, zoomed and rotated (`JXImageView`). Other images can be
    /// dropped on it.
    ///
    /// Fires [change listeners](Component::on_change) if image, scale or location were changed.
    JXImageView, Data
}

impl JXImageView {
    #[allow(clippy::new_without_default)]
    pub fn new() -> JXImageView {
        let c = Component::panel(BorderLayout::new(0, 0));
        let data = Data {
            image: RefCell::default(),
            scale: Cell::new(1.0),
            location: Cell::default(),
            editable: Cell::new(true),
            drag_enabled: Cell::new(false),
            export_name: RefCell::new("UntitledImage".into()),
            drag: Cell::default(),
            errors: ErrorSupport::default(),
        };
        let v = JXImageView::attach(c, data);
        c.set_painter(|g, c| {
            if !is_content_only(c) {
                c.paint_ui(g);
            }
            if let Some(v) = JXImageView::of(c) {
                v.paint(g);
            }
        });
        let bg = |v: u8| Color::rgb(v, v, v);
        set_background_painter(c, Some(Rc::new(MattePainter::new(checker_paint(bg(255), bg(250), 50)))));
        c.set_transfer_handler(Some(Rc::new(ImageTransfer)));
        flatlaf::ui::add_event_handler(c, Rc::new(|c, e| JXImageView::of(c).is_some_and(|v| v.handle_event(e))));
        v
    }
    fn changed(&self) {
        self.component.repaint();
        self.component.fire(ListenerKind::Change);
    }

    pub fn image(&self) -> Option<Image> {
        self.data.image.borrow().clone()
    }
    /// Shows an image in its original size in the center.
    pub fn set_image(&self, i: Option<Image>) {
        *self.data.image.borrow_mut() = i;
        self.data.location.set(None);
        self.data.scale.set(1.0);
        self.changed();
    }
    /// Loads an image (PNG).
    pub fn set_image_file(&self, file: &Path) -> std::io::Result<()> {
        let data = std::fs::read(file)?;
        let i = Image::decode_png(&data).ok_or_else(|| Error::new(ErrorKind::InvalidData, format!("unsupported image format: {}", file.display())))?;
        self.set_image(Some(i));
        if let Some(n) = file.file_stem() {
            self.set_export_name(&n.to_string_lossy());
        }
        Ok(())
    }
    /// Listeners are invoked if an image can not be loaded or saved.
    pub fn errors(&self) -> &ErrorSupport {
        &self.data.errors
    }
    pub fn scale(&self) -> f64 {
        self.data.scale.get()
    }
    pub fn set_scale(&self, s: f64) {
        self.data.scale.set(s.max(1e-3));
        self.changed();
    }
    /// Location of the center of the image, or `None` if it is in the center of the component.
    pub fn image_location(&self) -> Option<(f64, f64)> {
        self.data.location.get()
    }
    pub fn set_image_location(&self, p: Option<(f64, f64)>) {
        self.data.location.set(p);
        self.changed();
    }
    pub fn is_editable(&self) -> bool {
        self.data.editable.get()
    }
    /// Whether the user can move the image and drop other images.
    pub fn set_editable(&self, v: bool) {
        self.data.editable.set(v);
    }
    pub fn is_drag_enabled(&self) -> bool {
        self.data.drag_enabled.get()
    }
    /// Whether the image can be dragged to other components, instead of moving it.
    pub fn set_drag_enabled(&self, v: bool) {
        self.data.drag_enabled.set(v);
    }
    /// Name of the file for saved images, without extension.
    pub fn export_name(&self) -> String {
        self.data.export_name.borrow().clone()
    }
    pub fn set_export_name(&self, s: &str) {
        *self.data.export_name.borrow_mut() = s.to_string();
    }
    pub fn zoom_in(&self) {
        self.set_scale(self.scale() * 2.0);
    }
    pub fn zoom_out(&self) {
        self.set_scale(self.scale() / 2.0);
    }
    /// Rotates the image by 90 degrees.
    pub fn rotate(&self, clockwise: bool) {
        let Some(i) = self.image() else { return };
        let (w, h) = (i.width() as usize, i.height() as usize);
        let src = i.to_argb();
        let mut dst = Vec::with_capacity(w * h);
        for y in 0..w {
            for x in 0..h {
                dst.push(if clockwise { src[(h - 1 - x) * w + y] } else { src[x * w + w - 1 - y] });
            }
        }
        *self.data.image.borrow_mut() = Image::from_argb(h as u32, w as u32, &dst);
        self.changed();
    }
    pub fn save(&self, file: &Path) -> std::io::Result<()> {
        let data = self.image().and_then(|i| i.encode_png()).ok_or_else(|| Error::new(ErrorKind::InvalidInput, "no image"))?;
        std::fs::write(file, data)
    }

    //---- actions ----

    fn action(&self, id: &str, f: impl Fn(&JXImageView) + 'static) -> Rc<Action> {
        let a = Action::new(id, &text(&format!("ImageView.{id}")));
        let c = self.component;
        a.on_action(move |_| {
            if let Some(v) = c.is_alive().then(|| JXImageView::of(c)).flatten() {
                f(&v);
            }
        });
        a
    }
    /// Shows a dialog for choosing an image.
    pub fn open_action(&self) -> Rc<Action> {
        self.action("open", |v| {
            let chooser = Component::file_chooser(None);
            chooser.set_file_filter(Some(filter()));
            let v = v.clone();
            chooser.show_open_dialog(Some(v.component), move |chooser, approved| {
                if let Some(f) = chooser.selected_file().filter(|_| approved) {
                    v.report(v.set_image_file(&f));
                }
            });
        })
    }
    /// Shows a dialog for saving the image.
    pub fn save_action(&self) -> Rc<Action> {
        self.action("save", |v| {
            let chooser = Component::file_chooser(None);
            chooser.set_file_filter(Some(filter()));
            chooser.set_selected_file(Some(&chooser.current_directory().join(format!("{}.png", v.export_name()))));
            let v = v.clone();
            chooser.show_save_dialog(Some(v.component), move |chooser, approved| {
                if let Some(f) = chooser.selected_file().filter(|_| approved) {
                    v.report(v.save(&f));
                }
            });
        })
    }
    fn report(&self, r: std::io::Result<()>) {
        if let Err(e) = r {
            self.data.errors.fire(&e);
        }
    }
    pub fn rotate_clockwise_action(&self) -> Rc<Action> {
        self.action("rotateClockwise", |v| v.rotate(true))
    }
    pub fn rotate_counter_clockwise_action(&self) -> Rc<Action> {
        self.action("rotateCounterClockwise", |v| v.rotate(false))
    }
    pub fn zoom_in_action(&self) -> Rc<Action> {
        self.action("zoomIn", |v| v.zoom_in())
    }
    pub fn zoom_out_action(&self) -> Rc<Action> {
        self.action("zoomOut", |v| v.zoom_out())
    }

    //---- painting and events ----

    fn center(&self) -> (f64, f64) {
        self.image_location().unwrap_or((self.component.width() as f64 / 2.0, self.component.height() as f64 / 2.0))
    }
    fn paint(&self, g: &mut Graphics2D) {
        let Some(i) = self.image() else { return };
        let (cx, cy) = self.center();
        let s = self.scale();
        let (w, h) = (i.width() as f64 * s, i.height() as f64 * s);
        g.draw_image_scaled(&i, (cx - w / 2.0) as f32, (cy - h / 2.0) as f32, w as f32, h as f32);
    }
    fn handle_event(&self, e: &Event) -> bool {
        let (Event::Mouse(m), d) = (e, &self.data) else { return false };
        match m.kind {
            MouseEventKind::Pressed if m.button == MouseButton::Left && d.editable.get() && !d.drag_enabled.get() => {
                d.drag.set(Some((m.x, m.y)));
                true
            }
            MouseEventKind::Dragged => {
                let Some((x, y)) = d.drag.replace(d.drag.get().map(|_| (m.x, m.y))) else { return false };
                let (cx, cy) = self.center();
                self.set_image_location(Some((cx + (m.x - x) as f64, cy + (m.y - y) as f64)));
                true
            }
            MouseEventKind::Released => d.drag.take().is_some(),
            _ => false,
        }
    }
}

fn filter() -> FileFilter {
    FileFilter::extensions("PNG", &["png"])
}

/// Drags the image, and accepts images and files. Files are a `Vec<PathBuf>` or a text with one path or `file:` URL per line.
struct ImageTransfer;

fn dropped_file(d: &TransferData) -> Option<PathBuf> {
    if let Some(files) = d.object.as_ref().and_then(|o| o.downcast_ref::<Vec<PathBuf>>()) {
        return files.first().cloned();
    }
    let line = d.text.as_ref()?.lines().next()?.trim();
    let path = PathBuf::from(line.strip_prefix("file://").unwrap_or(line));
    path.is_file().then_some(path)
}
fn dropped_image(d: &TransferData) -> Option<Image> {
    d.object.as_ref().and_then(|o| o.downcast_ref::<Image>()).cloned()
}

impl TransferHandler for ImageTransfer {
    fn create_transferable(&self, c: Component) -> Option<TransferData> {
        JXImageView::of(c).filter(|v| v.is_drag_enabled())?.image().map(TransferData::object)
    }
    fn can_import(&self, t: &Transfer) -> bool {
        t.source != t.component && JXImageView::of(t.component).is_some_and(|v| v.is_editable()) && (dropped_image(&t.data).is_some() || dropped_file(&t.data).is_some())
    }
    fn import_data(&self, t: &Transfer) -> bool {
        let Some(v) = JXImageView::of(t.component).filter(|_| self.can_import(t)) else { return false };
        if let Some(i) = dropped_image(&t.data) {
            v.set_image(Some(i));
            return true;
        }
        let r = dropped_file(&t.data).map(|f| v.set_image_file(&f));
        let ok = matches!(r, Some(Ok(())));
        v.report(r.unwrap_or(Ok(())));
        ok
    }
}
