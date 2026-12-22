//! Tests bundled fonts and font families (port of `TestFlatInterFont`, `TestFlatJetBrainsMonoFont`, `TestFlatRobotoFont` and `TestFlatRobotoMonoFont`). Uses its own process because fonts are global.

use flatlaf::fonts;
use flatlaf::laf::themes::FlatLightLaf;
use flatlaf::laf::{self};
use flatlaf::util::font::Font;
use flatlaf::{ui_manager, Component};
use std::sync::atomic::{AtomicUsize, Ordering};

/// Available font families without the logical families, which always exist (as in Java).
fn physical_families() -> Vec<String> {
    const LOGICAL: [&str; 5] = ["Dialog", "DialogInput", "Monospaced", "SansSerif", "Serif"];
    let all = fonts::available_families();
    assert!(LOGICAL.iter().all(|f| all.iter().any(|a| a == f)));
    all.into_iter().filter(|f| !LOGICAL.contains(&f.as_str())).collect()
}

#[test]
fn bundled_fonts() {
    // use bundled fonts only
    std::env::set_var("FLATLAF_NO_SYSTEM_FONTS", "true");
    assert!(!fonts::family_exists("Inter"));
    assert!(!fonts::register_font_data(b"not a font".to_vec()));

    // loaded when used
    static COUNT: AtomicUsize = AtomicUsize::new(0);
    fonts::register_font_family_loader("Lazy", || {
        COUNT.fetch_add(1, Ordering::Relaxed);
    });
    assert!(fonts::available_families().contains(&"Lazy".to_string()));
    assert_eq!(COUNT.load(Ordering::Relaxed), 0);
    fonts::load_font_family("Lazy");
    assert!(!fonts::family_exists("Lazy"));
    assert_eq!(COUNT.load(Ordering::Relaxed), 1);

    flatlaf_fonts_inter::install_lazy();
    flatlaf_fonts_jetbrains_mono::install_lazy();
    flatlaf_fonts_roboto::install();
    flatlaf_fonts_roboto_mono::install();
    let families = ["Inter", "Inter Light", "Inter SemiBold", "JetBrains Mono", "Roboto", "Roboto Light", "Roboto Medium", "Roboto Mono"];
    assert_eq!(physical_families(), families);

    // all styles have their own face
    let mut seen = Vec::new();
    for f in families {
        assert!(fonts::family_exists(f), "{f}");
        let single = f.ends_with("Light") || f.ends_with("SemiBold") || f.ends_with("Medium");
        for style in [Font::PLAIN, Font::ITALIC, Font::BOLD, Font::BOLD | Font::ITALIC] {
            let name = fonts::face(f, style).unwrap().name().unwrap_or("").to_string();
            if !single || style & Font::BOLD == 0 {
                assert!(!seen.contains(&name), "{f} {style}: {name}");
                seen.push(name);
            }
        }
    }
    assert_eq!(physical_families(), families);

    laf::set_preferred_font_family(Some(flatlaf_fonts_inter::FAMILY));
    laf::set_preferred_light_font_family(Some(flatlaf_fonts_inter::FAMILY_LIGHT));
    laf::set_preferred_semibold_font_family(Some(flatlaf_fonts_inter::FAMILY_SEMIBOLD));
    laf::set_preferred_monospaced_font_family(Some(flatlaf_fonts_jetbrains_mono::FAMILY));
    FlatLightLaf::setup();
    assert_eq!(Component::label("x").font().unwrap().family(), "Inter");
    for (key, family) in [("light.font", "Inter Light"), ("semibold.font", "Inter SemiBold"), ("h1.font", "Inter SemiBold"), ("monospaced.font", "JetBrains Mono")] {
        assert_eq!(ui_manager::get_font(key).unwrap().family(), family, "{key}");
    }
}
