use flatlaf::graphics::FontMetrics;
use flatlaf::util::font::Font;
use std::collections::BTreeMap;
fn main() {
    let t = std::fs::read_to_string(std::env::args().nth(1).unwrap()).unwrap();
    let mut m: BTreeMap<String, (i32, i32, f32, String)> = BTreeMap::new();
    for l in t.lines() {
        let p: Vec<&str> = l.trim_end().split('\t').collect();
        let f = Font::new(p[1], p[2].parse().unwrap(), p[3].parse::<f32>().unwrap());
        let w = FontMetrics::with_scale(&f, p[7].parse().unwrap()).string_width_f(p[4]);
        let j: f32 = p[5].parse().unwrap();
        let e = m.entry(format!("{} style {} {} x{}", p[1], p[2], p[6], p[7])).or_default();
        e.0 += 1;
        if (w - j).abs() > 0.01 {
            e.1 += 1;
            if (w - j).abs() > e.2 { e.2 = (w - j).abs(); e.3 = format!("{} {}: java {j} rust {w}", p[3], p[4]); }
        }
    }
    for (k, v) in m { println!("RES {k}: {} of {} differ, max {} [{}]", v.1, v.0, v.2, v.3); }
}
