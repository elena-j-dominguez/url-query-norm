use std::io::{self, Read};
fn main() {
    let mut buf = String::new();
    let _ = io::stdin().read_to_string(&mut buf);
    for line in buf.lines().filter(|l| !l.trim().is_empty()) {
        if let Some((base, q)) = line.split_once('?') {
            let mut pairs: Vec<&str> = q.split('&').collect();
            pairs.sort_unstable();
            println!("{},{}", base, pairs.join("&"));
        }
    }
}
#[allow(dead_code)]
fn is_flag(s: &str) -> bool { s.starts_with('-') }
