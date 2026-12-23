//! Compares text metrics with those of Java.

use flatlaf::fonts;
use flatlaf::graphics::{FontMetrics, TextAntialiasing};
use flatlaf::util::font::Font;

#[test]
fn same_as_java() {
    // other versions of the fonts may be installed
    // SAFETY: there are no other tests in this program
    unsafe { std::env::set_var("FLATLAF_NO_SYSTEM_FONTS", "1") };
    flatlaf_fonts_inter::install();
    flatlaf_fonts_jetbrains_mono::install();
    flatlaf_fonts_roboto::install();
    flatlaf_fonts_roboto_mono::install();

    let mut errors = Vec::new();
    for line in include_str!("data/java_text_metrics.txt").lines().filter(|l| !l.starts_with('#')) {
        let [family, style, size, scale, metrics, widths] = line.split('\t').collect::<Vec<_>>().try_into().unwrap();
        assert!(fonts::family_exists(family), "{family}");
        let font = Font::new(family, style.parse().unwrap(), size.parse::<f32>().unwrap());
        let fm = FontMetrics::with_antialiasing(&font, scale.parse().unwrap(), TextAntialiasing::On);
        assert_eq!(format!("{} {} {}", fm.ascent(), fm.descent(), fm.leading()), metrics, "{family} {size}");
        for (c, width) in (' '..='~').zip(widths.split(' ')) {
            let actual = fm.string_width_f(&c.to_string());
            if (actual - width.parse::<f32>().unwrap()).abs() > 0.01 {
                errors.push(format!("{family} {style} {size} x{scale} '{c}': {actual} instead of {width}"));
            }
        }
    }
    assert!(errors.is_empty(), "{} errors: {:#?}", errors.len(), &errors[..errors.len().min(20)]);
}
