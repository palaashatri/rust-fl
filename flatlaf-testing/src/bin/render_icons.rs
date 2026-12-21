//! Renders all icons of a theme to PNG files: `render_icons <theme> <out dir> <scale>`.
//! Used to compare icons with the Java version.

use flatlaf::defaults::value::Value;
use flatlaf::graphics::Image;
use flatlaf::laf::themes::*;
use flatlaf::laf::LookAndFeel;
use flatlaf::ui_manager as uim;
use flatlaf::util::color::Color;

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let laf = match a[1].as_str() {
        "dark" => FlatDarkLaf::new(),
        "maclight" => FlatMacLightLaf::new(),
        "macdark" => FlatMacDarkLaf::new(),
        _ => FlatLightLaf::new(),
    };
    let keys: Vec<String> = laf.get_defaults().keys().map(|k| k.to_string()).collect();
    laf.setup();
    std::fs::create_dir_all(&a[2]).unwrap();
    let scale: i32 = a[3].parse().unwrap();
    for k in keys {
        if let Value::Icon(ic) = uim::get(&k) {
            let img = Image::paint(((ic.icon_width() + 4) * scale) as u32, ((ic.icon_height() + 4) * scale) as u32, |g| {
                g.set_color(Color::WHITE);
                g.fill_rect(0, 0, 999, 999);
                g.scale(scale as f32, scale as f32);
                ic.paint_icon(None, g, 2, 2);
            });
            if let Some(png) = img.and_then(|i| i.encode_png()) {
                std::fs::write(format!("{}/{}.png", a[2], k), png).unwrap();
            }
        }
    }
}
