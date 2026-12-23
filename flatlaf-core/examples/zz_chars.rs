use flatlaf::graphics::{FontMetrics, TextAntialiasing::*};
use flatlaf::util::font::Font;
use std::collections::BTreeMap;
fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let t = std::fs::read_to_string(&a[0]).unwrap();
    let mut m: BTreeMap<String, (i32, i32, f32, String, i32, i32, String)> = BTreeMap::new();
    let names = [("DejaVuSans.ttf", "DejaVu Sans"), ("Inter-Regular.otf", "Inter"), ("JetBrainsMono-Regular.ttf", "JetBrains Mono"), ("LiberationSans-Regular.ttf", "Liberation Sans"), ("NoHint.ttf", "DejaVuNoHint"), ("Roboto-Regular.ttf", "Roboto"), ("Roboto-Bold.ttf", "Roboto"), ("RobotoMono-Regular.ttf", "Roboto Mono")];
    for (f, _) in names { assert!(flatlaf::fonts::register_font_data(std::fs::read(format!("{}/{f}", a[1])).unwrap())); }
    for l in t.lines() {
        let p: Vec<&str> = l.trim_end().split('\t').collect();
        let (family, style) = match names.iter().find(|n| p[0].ends_with(n.0)) { Some(n) => (n.1, (n.0 == "Roboto-Bold.ttf") as i32), None => (p[0], p[1].parse().unwrap()) };
        let f = Font::new(family, style, p[2].parse::<f32>().unwrap());
        let fm = FontMetrics::with_antialiasing(&f, p[4].parse().unwrap(), [On, LcdHrgb, Off][p[3].parse::<usize>().unwrap()]);
        let e = m.entry(format!("{} style {} aa{} x{}", p[0], p[1], p[3], p[4])).or_default();
        let fmr = format!("{} {} {}", fm.ascent(), fm.descent(), fm.leading());
        if fmr != p[5] { e.4 += 1; e.6 = format!("{} java {} rust {fmr}", p[2], p[5]); }
        if fm.string_width("The quick brown fox").to_string() != p[6] { e.5 += 1; e.3 = format!("{} java {} rust {}", p[2], p[6], fm.string_width("The quick brown fox")); }
        let chars = (32u32..384).filter(|c| (*c < 127 || *c > 160) && *c != 173).map(|c| char::from_u32(c).unwrap());
        for (c, w) in chars.zip(p[7].split(',')) { if w != "-" {
            let (w, r): (f32, f32) = (w.parse().unwrap(), fm.string_width_f(&c.to_string()));
            e.0 += 1;
            if (w - r).abs() > 0.01 { e.1 += 1; if (w - r).abs() > e.2 { e.2 = (w - r).abs(); e.3 = format!("{} {c}: java {w} rust {r}", p[2]); } }
        } }
    }
    for (k, v) in m { println!("RES {k}: {}/{} chars max {} [{}]; strings {}; metrics {} [{}]", v.1, v.0, v.2, v.3, v.5, v.4, v.6); }
}
