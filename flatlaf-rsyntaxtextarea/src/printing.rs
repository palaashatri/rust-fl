//! Splits texts into printed pages (`RPrintUtilities`).
//!
//! The library has no access to printers, but pages can be painted into images.

use flatlaf::graphics::{FontMetrics, Graphics2D};
use flatlaf::{Color, Font, Rectangle};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Wrap {
    /// Long lines are wrapped at any char.
    Chars,
    /// Long lines are wrapped after words if possible.
    Words,
}

/// Paints pages of a text.
pub struct Printer {
    font: Font,
    rows: Vec<String>,
    /// location of the text on each page
    area: Rectangle,
    rows_per_page: usize,
}

impl Printer {
    /// Splits a text into pages. `area` is the location of the text on a page. Tabs are removed if their size is 0.
    pub fn new(text: &str, font: &Font, area: Rectangle, tab_size: usize, wrap: Wrap) -> Printer {
        let fm = FontMetrics::new(font);
        let mut rows = Vec::new();
        for line in text.split('\n') {
            let chars = expand_tabs(line, tab_size);
            let mut rest = &chars[..];
            loop {
                // number of chars that fit into the row
                let mut width = 0.0;
                let fits = rest.iter().take_while(|c| {
                    width += fm.string_width_f(c.encode_utf8(&mut [0; 4]));
                    width <= area.width as f32
                });
                let mut n = fits.count().max(1);
                if n >= rest.len() {
                    rows.push(rest.iter().collect());
                    break;
                }
                if wrap == Wrap::Words {
                    n = rest[..n].iter().rposition(|c| " \t,.;?!".contains(*c)).map_or(n, |i| i + 1);
                }
                rows.push(rest[..n].iter().collect());
                rest = &rest[n..];
            }
        }
        Printer { font: font.clone(), rows, area, rows_per_page: (area.height / fm.height()).max(1) as usize }
    }
    pub fn page_count(&self) -> usize {
        self.rows.len().div_ceil(self.rows_per_page)
    }
    /// The lines of a page.
    pub fn rows(&self, page: usize) -> &[String] {
        self.rows.chunks(self.rows_per_page).nth(page).unwrap_or_default()
    }
    /// Paints a page. Returns `false` if there is no such page.
    pub fn print(&self, g: &mut Graphics2D, page: usize) -> bool {
        let fm = FontMetrics::new(&self.font);
        g.set_color(Color::BLACK);
        g.set_font(&self.font);
        for (i, row) in self.rows(page).iter().enumerate() {
            g.draw_string(row, self.area.x as f32, (self.area.y + fm.ascent() + 1 + i as i32 * fm.height()) as f32);
        }
        page < self.page_count()
    }
}

fn expand_tabs(line: &str, tab_size: usize) -> Vec<char> {
    let mut out = Vec::with_capacity(line.len());
    for c in line.chars() {
        match c {
            '\t' if tab_size == 0 => {}
            '\t' => out.resize(out.len() + tab_size - out.len() % tab_size, ' '),
            c => out.push(c),
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pages() {
        let font = Font::new(Font::MONOSPACED, Font::PLAIN, 12.0);
        let fm = FontMetrics::new(&font);
        let area = Rectangle::new(10, 10, (fm.string_width_f("aaaaaaaaaa") + 0.5) as i32 + 1, fm.height() * 2);
        let print = |wrap| {
            let p = Printer::new("foo, bar baz\n\tb\nabcdefghijklm", &font, area, 4, wrap);
            (0..p.page_count()).map(|i| p.rows(i).join("|")).collect::<Vec<_>>()
        };
        assert_eq!(print(Wrap::Words), ["foo, bar |baz", "    b|abcdefghij", "klm"]);
        assert_eq!(print(Wrap::Chars), ["foo, bar b|az", "    b|abcdefghij", "klm"]);
    }
}
