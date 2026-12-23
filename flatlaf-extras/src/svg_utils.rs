//! Utility methods for SVG (port of `FlatSVGUtils`).

use flatlaf::graphics::Image;
use flatlaf::Color;

use crate::svg_icon::load_svg;
use crate::{resources, SvgDocument};

/// Sizes of window icons, for scale factors from 100% to 400%.
const WINDOW_ICON_SIZES: [u32; 7] = [16, 20, 24, 28, 32, 48, 64];

/// Creates from the SVG resource images in various sizes, which can be used as window icons
/// (see [`flatlaf::swing::window::set_icon_images`]).
///
/// Returns no images if the resource can not be loaded.
pub fn create_window_icon_images(svg_name: &str) -> Vec<Image> {
    let Some(document) = load_svg(svg_name) else { return Vec::new() };
    WINDOW_ICON_SIZES.iter().filter_map(|s| document_to_image(&document, *s, *s)).collect()
}

/// Creates an image with the given size from an SVG resource.
pub fn svg_to_image(svg_name: &str, width: u32, height: u32) -> Option<Image> {
    document_to_image(&*load_svg(svg_name)?, width, height)
}

/// Creates an image from an SVG resource, scaled by a factor.
pub fn svg_to_image_scaled(svg_name: &str, scale_factor: f32) -> Option<Image> {
    let document = load_svg(svg_name)?;
    let size = |v: f32| (v * scale_factor) as u32;
    document_to_image(&document, size(document.width()), size(document.height()))
}

/// Creates an image from SVG data.
pub fn svg_data_to_image(data: &[u8], width: u32, height: u32) -> Option<Image> {
    document_to_image(&SvgDocument::load(data).ok()?, width, height)
}

/// Creates an image with the given size from an SVG document.
pub fn document_to_image(document: &SvgDocument, width: u32, height: u32) -> Option<Image> {
    Image::paint(width, height, |g| {
        g.scale(width as f32 / document.width(), height as f32 / document.height());
        document.render(g, Color::BLACK, &|c| c);
    })
}

/// Whether the SVG resource exists.
pub fn exists(svg_name: &str) -> bool {
    resources::exists(svg_name)
}
