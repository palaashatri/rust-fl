//! Component painting (`JComponent.paint` / `paintComponent` / `paintBorder` /
//! `paintChildren`).

use crate::graphics::Graphics2D;
use crate::ui::component::Component;

/// Paints a component (in its own coordinate system) and its children.
pub fn paint_component(c: Component, g: &mut Graphics2D) {
    if !c.is_visible() {
        return;
    }
    let w = c.width();
    let h = c.height();
    if w <= 0 || h <= 0 {
        return;
    }
    c.run_in_scope(|| match c.with(|d| d.paint_filter.clone()) {
        Some(f) => f(g, c, &|g| paint_in_scope(c, g, w, h)),
        None => paint_in_scope(c, g, w, h),
    });
}

fn paint_in_scope(c: Component, g: &mut Graphics2D, w: i32, h: i32) {
    g.save();
    // paintComponent
    let painter = c.with(|d| d.painter.clone());
    let ui = c.ui();
    if painter.is_some() || ui.is_some() {
        g.save();
        g.set_font(&c.font_or_default());
        if let Some(fg) = c.foreground() {
            g.set_color(fg);
        }
        match (painter, ui) {
            (Some(p), _) => p(g, c),
            (None, Some(ui)) => ui.update(g, c),
            _ => {}
        }
        g.restore();
    } else if c.is_opaque() {
        if let Some(bg) = c.background() {
            g.set_color(bg);
            g.fill_rect(0, 0, w, h);
        }
    }
    // paintBorder
    if let Some(b) = c.border().filter(|_| c.prop("borderPainted").as_bool() != Some(false)) {
        g.save();
        b.paint_border(c, g, 0, 0, w, h);
        g.restore();
    }
    // paintChildren (reverse z-order: last child is painted first, like Swing)
    let children = c.children();
    for ch in children.iter().rev() {
        paint_child(*ch, g);
    }
    if let Some(ui) = c.ui() {
        ui.paint_overlay(g, c);
    }
    g.restore();
}

/// Paints a child at its location with clipping to its bounds.
pub fn paint_child(ch: Component, g: &mut Graphics2D) {
    if !ch.is_visible() {
        return;
    }
    let b = ch.bounds();
    if b.width <= 0 || b.height <= 0 {
        return;
    }
    if !g.hit_clip(b.x, b.y, b.width, b.height) {
        return;
    }
    g.save();
    g.translate(b.x as f32, b.y as f32);
    g.clip_rect(0.0, 0.0, b.width as f32, b.height as f32);
    paint_component(ch, g);
    g.restore();
}
