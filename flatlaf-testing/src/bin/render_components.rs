//! Renders the component scenes to PNG files and writes preferred sizes:
//! `render_components <theme> <out dir> <scale>`. Used to compare with the Java version.

fn main() {
    let a: Vec<String> = std::env::args().collect();
    flatlaf_testing::scenes::render_all(&a[1], std::path::Path::new(&a[2]), a[3].parse().unwrap());
}
