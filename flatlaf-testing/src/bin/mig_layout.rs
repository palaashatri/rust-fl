//! Reads layouts from standard input, see [`flatlaf_testing::mig`].
use std::io::Read;

fn main() {
    let mut s = String::new();
    std::io::stdin().read_to_string(&mut s).unwrap();
    print!("{}", flatlaf_testing::mig::run(&s));
}
