//! Compares filters, painters, effects and borders with values that were measured in SwingX.
//!
//! `data/painters.txt` has the premultiplied average colors of blocks of the painted images.

use std::collections::HashMap;
use std::rc::Rc;

use flatlaf::graphics::{Graphics2D, Image, Paint, Segment, Shape, Transform};
use flatlaf::icons::{Icon, ImageIcon};
use flatlaf::ui::border::Border;
use flatlaf::{Color, Component, Insets};
use flatlaf_swingx::blend::BlendMode;
use flatlaf_swingx::borders::{DropShadowBorder, IconBorder, MatteBorderExt};
use flatlaf_swingx::effects::{AreaEffect, NeonBorderEffect, PathEffect, Side};
use flatlaf_swingx::geom::{polygon, star_polygon, Morphing2D, Star2D};
use flatlaf_swingx::image_filters::*;
use flatlaf_swingx::paint_utils as pu;
use flatlaf_swingx::painter::*;
use flatlaf_swingx::Direction;

const R: Color = Color::rgb(200, 60, 40);
const B: Color = Color::rgb(40, 80, 200);

fn expected() -> HashMap<String, String> {
    include_str!("data/painters.txt").lines().filter_map(|l| l.split_once(' ')).fold(HashMap::new(), |mut m, (k, v)| {
        // names with a second part
        let (k, v) = match k {
            "paint" | "apply" | "blend" | "dropshadow" | "iconborder" | "morph" | "hsl" => v.split_once(' ').map_or((k.into(), v), |(n, v)| (format!("{k} {n}"), v)),
            _ => (k.to_string(), v),
        };
        m.insert(k, v.to_string());
        m
    })
}

fn blocks(i: &Image, n: usize) -> Vec<u8> {
    let (w, h, argb) = (i.width() as usize, i.height() as usize, i.to_argb());
    let mut out = Vec::new();
    for y in (0..h).step_by(n) {
        for x in (0..w).step_by(n) {
            let mut sum = [0u32; 4];
            for p in (y..y + n).flat_map(|v| &argb[v * w + x..v * w + x + n]) {
                let [a, r, g, b] = p.to_be_bytes().map(u32::from);
                [a, r * a / 255, g * a / 255, b * a / 255].iter().zip(&mut sum).for_each(|(v, s)| *s += v);
            }
            out.extend(sum.map(|s| (s / (n * n) as u32) as u8));
        }
    }
    out
}

fn bytes(hex: &str) -> Vec<u8> {
    (0..hex.len() / 2).map(|i| u8::from_str_radix(&hex[i * 2..i * 2 + 2], 16).unwrap()).collect()
}

/// Largest difference and its index.
fn difference(a: &[u8], b: &[u8]) -> (u8, usize) {
    assert_eq!(a.len(), b.len());
    a.iter().zip(b).enumerate().map(|(i, (a, b))| (a.abs_diff(*b), i)).max_by_key(|x| x.0).unwrap()
}

/// Collects all differences, so that one run shows all of them.
#[derive(Default)]
struct Checks {
    expected: HashMap<String, String>,
    errors: Vec<String>,
}

impl Checks {
    fn new() -> Checks {
        Checks { expected: expected(), errors: Vec::new() }
    }
    fn image(&mut self, name: &str, i: &Image, block: usize, tolerance: u8) {
        let hex = self.expected[name].split(' ').next_back().unwrap();
        let (mut got, mut want) = (blocks(i, block), bytes(hex));
        if name.starts_with("dropshadow") {
            // Java mixes the color with black
            for v in [&mut got, &mut want] {
                v.chunks_mut(4).for_each(|c| c[1..].fill(0));
            }
        }
        let (d, at) = difference(&got, &want);
        if d > tolerance {
            let (columns, at) = (i.width() as usize / block, at / 4);
            self.errors.push(format!("{name}: {d} at block {},{}", at % columns, at / columns));
            if let Some(dir) = std::env::var_os("PAINTERS_OUT") {
                std::fs::write(std::path::Path::new(&dir).join(format!("{name}.png")), i.encode_png().unwrap()).unwrap();
            }
        }
    }
    fn paint(&mut self, name: &str, p: impl Painter, tolerance: u8) {
        self.image(&format!("paint {name}"), &image(|g| p.paint(g, None, 100, 60)), 10, tolerance);
    }
    fn finish(self) {
        assert!(self.errors.is_empty(), "\n{}", self.errors.join("\n"));
    }
}

fn image(f: impl FnOnce(&mut Graphics2D)) -> Image {
    Image::paint(100, 60, f).unwrap()
}

fn source(w: u32, h: u32) -> Image {
    let mut argb = Vec::new();
    for y in 0..h {
        for x in 0..w {
            let inside = x >= 2 && x < w - 2 && y >= 2 && y < h - 2;
            let a = if x == w / 2 { 128 } else if inside { 255 } else { 0 };
            argb.push(if a == 0 { 0 } else { (a << 24) | ((x * 255 / w) << 16) | ((y * 255 / h) << 8) | ((x * y * 7) & 255) });
        }
    }
    Image::from_argb(w, h, &argb).unwrap()
}

#[test]
fn filters() {
    let e = expected();
    // the original values, because an image stores premultiplied ones
    let argb = |hex: &str| bytes(hex).chunks(4).map(|c| u32::from_be_bytes([c[0], c[1], c[2], c[3]])).collect::<Vec<_>>();
    let src = argb(&e["src"]);
    let check = |name: &str, f: &dyn ImageFilter, tolerance: u8| {
        let out: Vec<u8> = f.filter_argb(16, 12, &src).iter().flat_map(|p| p.to_be_bytes()).collect();
        let d = difference(&out, &bytes(&e[name]));
        assert!(d.0 <= tolerance, "{name}: {d:?}");
    };
    check("fast3", &FastBlurFilter { radius: 3 }, 0);
    check("gauss3", &GaussianBlurFilter { radius: 3 }, 2);
    check("stack3", &StackBlurFilter::new(3), 0);
    check("stack2_2", &StackBlurFilter { radius: 2, iterations: 2 }, 0);
    check("tint", &ColorTintFilter { color: Color::rgb(200, 100, 50), mix: 0.3 }, 0);
    assert_eq!(StackBlurFilter::new(5).effective_radius(), 15);
}

#[test]
fn blend_modes() {
    let e = expected();
    let pairs = [(0xff406080, 0xffc89632), (0xff808080, 0xff10f0a0), (0xffe01090, 0xff30a0ff), (0x80406080, 0xc0c89632u32)];
    let mut errors = Vec::new();
    for mode in BlendMode::ALL {
        // `ColorBurn` is COLOR_BURN
        let name: String = format!("{mode:?}").char_indices().flat_map(|(i, c)| (i > 0 && c.is_uppercase()).then_some('_').into_iter().chain([c.to_ascii_uppercase()])).collect();
        let want: Vec<u32> = e[&format!("blend {name}")].split(' ').map(|h| u32::from_str_radix(h, 16).unwrap()).collect();
        let got: Vec<u32> = [1.0, 0.5].iter().flat_map(|a| pairs.map(|(d, s)| mode.blend(s, d, *a))).collect();
        // the conversion of HSL colors rounds differently
        let bytes = |v: &[u32]| v.iter().flat_map(|v| v.to_be_bytes()).collect::<Vec<_>>();
        if difference(&bytes(&got), &bytes(&want)).0 > 1 {
            errors.push(format!("{name}\n  {want:08x?}\n  {got:08x?}"));
        }
    }
    assert!(errors.is_empty(), "\n{}", errors.join("\n"));
    let i = |c| flatlaf_swingx::blend::solid_image(2, 2, c).unwrap();
    assert_eq!(BlendMode::Add.blend_images(&i(R), &i(B), 1.0).unwrap().pixel(1, 1), Some(Color::rgb(240, 140, 240)));
}

#[test]
fn colors() {
    for (k, v) in expected().iter().filter(|(k, _)| k.starts_with("hsl")) {
        let v: Vec<&str> = v.split(' ').collect();
        let c = Color::from_rgb_u32(u32::from_str_radix(&k[4..], 16).unwrap());
        let hsl = pu::rgb_to_hsl(c);
        assert_eq!(hsl.map(|v| format!("{v:.4}"))[..], v[..3]);
        let c = pu::to_hex_string(pu::hsl_to_rgb(hsl[0], hsl[1], hsl[2]));
        assert!(difference(&bytes(&c[1..]), &bytes(v[3])).0 <= 1);
    }
    let k = Color::rgb(200, 100, 50);
    assert_eq!(pu::interpolate(Color::BLUE, k, 0.3).argb(), 0xff3c1ec2);
    assert_eq!(pu::interpolate(Color::rgba(1, 2, 3, 40), k, 0.75).argb(), 0xc9964c26);
    assert_eq!(pu::set_saturation(k, 0.4).argb(), 0xffc89378);
    assert_eq!(pu::set_brightness(k, 0.4).argb(), 0xff66331a);
}

fn gradient(x2: f32, y2: f32) -> Paint {
    Paint::Gradient { x1: 0.0, y1: 0.0, color1: R, x2, y2, color2: B }
}

fn clip_corner(g: &mut Graphics2D, _: Option<Component>, _: i32, _: i32) {
    g.clip(&flatlaf::ui::flat_ui_utils::create_path(&[0.0, 0.0, 100.0, 0.0, 100.0, 60.0, 11.0, 60.0, 0.0, 30.0]));
}

#[test]
fn painters() {
    let mut c = Checks::new();
    let radial = Paint::RadialGradient { x: 50.0, y: 30.0, radius: 40.0, fractions: vec![0.0, 1.0], colors: vec![R, B] };
    c.paint("matte", MattePainter::new(R), 0);
    c.paint("matte_g", MattePainter::new(gradient(1.0, 0.0)), 8);
    c.paint("matte_gs", MattePainter::stretched(gradient(1.0, 0.0)), 3);
    c.paint("matte_gvs", MattePainter::stretched(gradient(0.0, 1.0)), 3);
    c.paint("matte_r", MattePainter::new(radial.clone()), 3);
    c.paint("matte_rs", MattePainter::stretched(radial), 3);

    c.paint("rect", RectanglePainter::default(), 2);
    c.paint("rect_cc", RectanglePainter::new(R, B), 2);
    c.paint("rect_ins", RectanglePainter::default().with_insets(Insets::new(10, 20, 5, 30)), 2);
    let rounded = |i: i32, w: f32| RectanglePainter::new(R, B).with_insets(Insets::new(i, i, i, i)).with_border_width(w);
    c.paint("rect_round", rounded(5, 4.0).rounded(20), 4);
    for style in [Style::Both, Style::Filled, Style::Outline, Style::None] {
        c.paint(&format!("rect_{}", format!("{style:?}").to_uppercase()), rounded(0, 6.0).with_style(style), 2);
    }
    let mut r = RectanglePainter::new(R, Color::BLACK).with_size(40, 30).rounded(12);
    c.paint("rect_wh", r.clone(), 4);
    r.placement.horizontal = HorizontalAlignment::Right;
    r.placement.vertical = VerticalAlignment::Top;
    c.paint("rect_rt", r, 4);

    c.paint("checker", CheckerboardPainter::default(), 1);
    c.paint("checker2", CheckerboardPainter { dark: Paint::Color(R), light: Paint::Color(B), square_size: 20.0 }, 0);
    let pin = |angle, stripe_width, spacing| PinstripePainter { stripe_width, spacing, ..PinstripePainter::new(R, angle) };
    c.paint("pin0", pin(0.0, 5.0, 10.0), 2);
    c.paint("pin90", pin(90.0, 5.0, 10.0), 2);
    // Java moves the ends of stripes to whole pixels
    c.paint("pin30", pin(30.0, 8.0, 12.0), 10);
    c.paint("pin45", pin(45.0, 8.0, 12.0), 26);
    // Java does not paint the stripe in the bottom left corner
    c.paint("pinm20", CompoundPainter { clip_preserved: true, ..CompoundPainter::new(vec![Rc::new(clip_corner), Rc::new(pin(-20.0, 8.0, 12.0))]) }, 8);
    c.paint("gloss", GlossPainter::default(), 2);
    c.paint("gloss_b", GlossPainter { paint: Paint::Color(R), bottom: true }, 8);

    let m: Rc<dyn Painter> = Rc::new(MattePainter::new(R));
    let k: Rc<dyn Painter> = Rc::new(CheckerboardPainter { dark: Paint::Color(Color::TRANSPARENT), light: Paint::Color(B), square_size: 20.0 });
    c.paint("comp", CompoundPainter::new(vec![m.clone(), k.clone()]), 0);
    c.paint("alpha", AlphaPainter { painters: vec![m.clone(), k.clone()], alpha: 0.4 }, 2);
    c.paint("comp_t", CompoundPainter { transform: Some(Transform::from_rotate(0.3f32.to_degrees())), ..CompoundPainter::new(vec![m, k]) }, 4);

    let star = Star2D { x: 0.0, y: 0.0, inner_radius: 10.0, outer_radius: 25.0, branches: 5 }.shape();
    let shape = |style| {
        let mut p = ShapePainter::new(star.clone(), R);
        p.area.style = style;
        p
    };
    c.paint("shape_f", ShapePainter { placement: Placement { horizontal: HorizontalAlignment::Left, ..Placement::default() }, ..shape(Style::Filled) }, 4);

    let blurred = RectanglePainter::new(R, None).with_insets(Insets::new(15, 15, 15, 15));
    c.paint("filter", FilterPainter { painter: Rc::new(blurred), filters: vec![Rc::new(GaussianBlurFilter { radius: 4 })] }, 2);
    c.paint("checkerpaint", MattePainter::new(pu::default_checker_paint()), 0);
    c.paint("checkerpaint2", MattePainter::new(pu::checker_paint(R, B, 12)), 0);
    c.finish();
}

#[test]
fn busy_painter() {
    let gray = [0u8, 0xc0, 0xc0, 0xc0, 0xc0, 0x90, 0x60, 0x30];
    let check = |frame, direction, gray: [u8; 8]| {
        let i = image(|g| BusyPainter { frame, direction, ..BusyPainter::new(40) }.paint(g, None, 100, 60));
        for (k, v) in gray.into_iter().enumerate() {
            let a = (k as f32 * 45.0).to_radians();
            assert_eq!(i.pixel((20.0 + 14.0 * a.cos()) as u32, (20.0 + 14.0 * a.sin()) as u32), Some(Color::rgb(v, v, v)), "point {k}");
        }
    };
    check(0, Direction::Right, gray);
    check(0, Direction::Left, std::array::from_fn(|k| gray[(8 - k) % 8]));
    check(-1, Direction::Right, [0xc0; 8]);
}

#[test]
fn layouts() {
    use flatlaf::ui::LayoutManager;
    use flatlaf_swingx::{HorizontalLayout, StackLayout, VerticalLayout, WrapLayout};
    let check = |layout: Rc<dyn LayoutManager>, preferred: (i32, i32), bounds: [[i32; 4]; 4]| {
        let p = Component::panel(layout);
        p.set_border(Some(Rc::new(flatlaf::ui::border::EmptyBorder::new(Insets::new(1, 2, 3, 4)))));
        for i in 0..5 {
            let c = Component::panel(flatlaf::swing::layout::FlowLayout::centered());
            c.set_preferred_size(Some(flatlaf::Dimension::new(20 + i * 10, 10 + i * 4)));
            c.set_visible(i != 1);
            p.add(c);
        }
        p.set_size(100, 60);
        let d = p.preferred_size();
        assert_eq!((d.width, d.height), preferred);
        p.do_layout();
        let b: Vec<[i32; 4]> = p.children().iter().filter(|c| c.is_visible()).map(|c| c.bounds()).map(|b| [b.x, b.y, b.width, b.height]).collect();
        assert_eq!(b, bounds);
    };
    check(HorizontalLayout::new(5), (191, 30), [[2, 1, 20, 56], [27, 1, 40, 56], [72, 1, 50, 56], [127, 1, 60, 56]]);
    check(VerticalLayout::new(5), (66, 95), [[2, 1, 94, 10], [2, 16, 94, 18], [2, 39, 94, 22], [2, 66, 94, 26]]);
    check(WrapLayout::new(flatlaf::swing::layout::FlowAlign::Left, 5, 5), (81, 90), [[7, 10, 20, 10], [32, 6, 40, 18], [7, 29, 50, 22], [7, 56, 60, 26]]);
    check(Rc::new(StackLayout), (66, 30), [[0, 0, 100, 60]; 4]);
}

#[test]
fn image_painter() {
    let mut c = Checks::new();
    let i = source(24, 16);
    let p = || ImagePainter::new(i.clone());
    for (name, horizontal) in [("img_LEFT", HorizontalAlignment::Left), ("img_CENTER", HorizontalAlignment::Center), ("img_RIGHT", HorizontalAlignment::Right)] {
        c.paint(name, ImagePainter { placement: Placement { horizontal, vertical: VerticalAlignment::Bottom, ..Placement::default() }, ..p() }, 1);
    }
    for scale_type in [ScaleType::InsideFit, ScaleType::OutsideFit, ScaleType::Distort] {
        // the interpolation is different
        c.paint(&format!("img_{scale_type:?}"), ImagePainter { scale_to_fit: true, scale_type, ..p() }, 24);
    }
    c.paint("img_hr", ImagePainter { horizontal_repeat: true, ..p() }, 1);
    c.paint("img_vr", ImagePainter { vertical_repeat: true, ..p() }, 1);
    c.paint("img_hvr", ImagePainter { horizontal_repeat: true, vertical_repeat: true, ..p() }, 1);
    c.paint("img_fh", ImagePainter { placement: Placement { fill_horizontal: true, ..Placement::default() }, ..p() }, 24);
    c.paint("img_ins", ImagePainter { placement: Placement { insets: Insets::new(0, 20, 0, 0), ..Placement::default() }, ..p() }, 1);
    let area = Area { border: Some(Paint::Color(R)), border_width: 3.0, ..Area::filled(B) };
    c.paint("img_border", ImagePainter { area, ..p() }, 2);
    c.finish();
}

#[test]
fn effects() {
    let mut c = Checks::new();
    let neon = |side| NeonBorderEffect { edge_color: R, center_color: B, width: 8, side };
    let effects: [(&str, Rc<dyn AreaEffect>); 7] = [
        ("shadow", Rc::new(PathEffect::shadow())),
        ("glow", Rc::new(PathEffect::glow())),
        ("innerglow", Rc::new(PathEffect::inner_glow())),
        ("innershadow", Rc::new(PathEffect::inner_shadow())),
        ("neon", Rc::new(NeonBorderEffect::default())),
        ("neon_in", Rc::new(neon(Side::Inside))),
        ("neon_out", Rc::new(neon(Side::Outside))),
    ];
    for (name, e) in effects {
        c.image(&format!("apply {name}"), &image(|g| {
            g.set_antialiasing(false);
            e.apply(g, &Shape::rect(20.0, 15.0, 50.0, 30.0), 100, 60);
        }), 10, 18);
        let mut r = RectanglePainter::new(Color::GRAY, None).with_insets(Insets::new(15, 15, 15, 15));
        r.area.effects.push(e);
        c.paint(&format!("fx_{name}"), r.clone(), 18);
        c.paint(&format!("fxn_{name}"), r.with_style(Style::None), 18);
    }
    c.finish();
}

#[test]
fn borders() {
    let mut c = Checks::new();
    let pan = Component::panel(flatlaf::swing::layout::BorderLayout::new(0, 0));
    let shadow = |c, n| DropShadowBorder::new(c, n);
    let shadows = [
        DropShadowBorder::default(),
        shadow(R, 8),
        DropShadowBorder::default().with_sides(false, true, true, true),
        shadow(R, 10).with_opacity(0.8).with_corner_size(14).with_sides(true, true, true, true),
        shadow(B, 6).with_sides(false, true, true, false),
        shadow(B, 6).with_sides(true, false, false, true),
    ];
    for (i, b) in shadows.iter().enumerate() {
        let name = format!("dropshadow {i}");
        let n = b.border_insets(pan);
        assert!(c.expected[&name].starts_with(&format!("[top={},left={},bottom={},right={}]", n.top, n.left, n.bottom, n.right)), "{name}");
        c.image(&name, &image(|g| b.paint_border(pan, g, 0, 0, 100, 60)), 5, 8);
    }

    let icon: Rc<dyn Icon> = Rc::new(ImageIcon::new(source(8, 6)));
    for (name, trailing) in [("iconborder 3", true), ("iconborder 7", false), ("iconborder 10", false), ("iconborder 11", true)] {
        let b = IconBorder { trailing, padding: 3, ..IconBorder::new(icon.clone()) };
        c.image(name, &image(|g| b.paint_border(pan, g, 0, 0, 100, 60)), 10, 1);
    }

    let colors = [R, B, Color::GREEN, Color::YELLOW, Color::CYAN, Color::MAGENTA, Color::GRAY, Color::PINK];
    let tiles = colors.map(|c| {
        let tile = Image::paint(10, 10, |g| {
            g.set_color(c);
            g.fill_rect(0, 0, 10, 10);
            g.set_color(Color::BLACK);
            g.fill_rect(0, 0, 5, 5);
        });
        Rc::new(ImageIcon::new(tile.unwrap())) as Rc<dyn Icon>
    });
    for (name, n) in [("matteext", 8), ("matteext2", 2)] {
        let b = MatteBorderExt::new(Insets::new(10, 15, 20, 10), tiles[..n].to_vec());
        c.image(name, &image(|g| b.paint_border(pan, g, 0, 0, 100, 60)), 5, 1);
    }
    c.finish();
}

fn path(s: &Shape) -> String {
    let f = |v: &[f32]| v.iter().map(|v| format!("{:.2}", if v.abs() < 0.005 { 0.0 } else { *v })).collect::<Vec<_>>().join(",");
    let segment = |s: &Segment| match *s {
        Segment::MoveTo(x, y) => format!("M{}", f(&[x, y])),
        Segment::LineTo(x, y) => format!("L{}", f(&[x, y])),
        Segment::QuadTo(a, b, x, y) => format!("Q{}", f(&[a, b, x, y])),
        Segment::CubicTo(a, b, c, d, x, y) => format!("C{}", f(&[a, b, c, d, x, y])),
        Segment::Close => "Z".into(),
    };
    s.to_path().segments.iter().map(segment).collect()
}

#[test]
fn shapes() {
    let e = expected();
    assert_eq!(path(&polygon(5, 20, true)), e["poly5"]);
    assert_eq!(path(&polygon(5, 20, false)), e["poly5f"]);
    assert_eq!(path(&star_polygon(4, 10, 20, true)), e["poly4"]);
    assert_eq!(path(&star_polygon(6, 20, 10, false)), e["poly6"]);
    let star = Star2D { x: 5.0, y: 6.0, inner_radius: 10.0, outer_radius: 25.0, branches: 5 };
    assert_eq!(path(&star.shape()), e["star"].split(' ').next().unwrap());

    let mut m = Morphing2D::new(&Shape::rect(0.0, 0.0, 40.0, 20.0), &Shape::ellipse(10.0, 10.0, 20.0, 20.0));
    let bounds = |m: &Morphing2D| {
        let b = m.shape().bounds();
        [b.x, b.y, b.width, b.height].map(|v| v.round())
    };
    assert_eq!(bounds(&m), [0.0, 0.0, 40.0, 20.0]);
    m.morphing = 1.0;
    assert_eq!(bounds(&m), [10.0, 10.0, 20.0, 20.0]);
    m.morphing = 0.5;
    // Java aligns the corners in the same way
    assert_eq!(path(&m.shape()).split('C').next(), e["morph 0.5"].split('C').next());
}

#[test]
fn images() {
    let i = |w, h| pu::thumbnail(&source(w, h), 20).map(|i| (i.width(), i.height()));
    assert_eq!((i(64, 48), i(48, 64)), (Some((20, 15)), Some((15, 20))));
    let mut c = Checks::new();
    let tile = image(|g| pu::tile_stretch_paint(g, &source(30, 30), flatlaf::Rectangle::new(0, 0, 100, 60), Insets::new(8, 8, 8, 8)));
    c.image("tile", &tile, 10, 40);
    c.finish();
}

#[test]
fn shadow_and_reflection() {
    let red = |w: usize, h: usize| Image::from_argb(w as u32, h as u32, &vec![0xffff0000; w * h]).unwrap();
    let row = |i: &Image, y: u32| (0..i.width()).map(|x| i.pixel(x, y).unwrap().a).collect::<Vec<_>>();
    let s = shadow(&red(20, 20), 5, 0.5, Color::BLACK).unwrap();
    assert_eq!((s.width(), s.height()), (30, 30));
    let edge = [0, 0x0c, 0x19, 0x26, 0x33, 0x3f, 0x4c, 0x59, 0x66, 0x72, 0x7f];
    assert_eq!(row(&s, 15)[..11], edge);
    assert_eq!(row(&s, 15)[20..], std::array::from_fn::<u8, 10, _>(|i| edge[10 - i]));
    assert_eq!(row(&s, 0), [0; 30]);

    let r = ReflectionRenderer::default();
    let i = r.append_reflection(&red(8, 20)).unwrap();
    let column: Vec<u8> = (0..i.height()).map(|y| i.pixel(4, y).unwrap().a).collect();
    assert_eq!(column[20..], [0x59, 0x4d, 0x42, 0x37, 0x2c, 0x21, 0x16, 0x0b]);
    let r = ReflectionRenderer { blur_radius: 1, ..r };
    let size = |i: Option<Image>| i.map(|i| (i.width(), i.height()));
    assert_eq!((size(r.create_reflection(&red(8, 20))), size(r.append_reflection(&red(8, 20)))), (Some((14, 14)), Some((14, 34))));
}
