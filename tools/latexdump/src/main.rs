// Oracle for src/latex: runs Leaf's latex.rs over NUL-separated inputs and
// writes NUL-separated outputs. A panic is written as "<PANIC>".
mod latex;

use std::io::{Read, Write};

fn main() {
    let path = std::env::args().nth(1).expect("usage: latexdump INPUTS");
    let mut bytes = Vec::new();
    std::fs::File::open(path).unwrap().read_to_end(&mut bytes).unwrap();
    let text = String::from_utf8(bytes).unwrap();
    std::panic::set_hook(Box::new(|_| {}));
    let mut out: Vec<String> = Vec::new();
    for input in text.split('\0') {
        let owned = input.to_string();
        let result = std::panic::catch_unwind(move || latex::to_unicode(&owned));
        out.push(result.unwrap_or_else(|_| "<PANIC>".to_string()));
    }
    std::io::stdout().write_all(out.join("\0").as_bytes()).unwrap();
}
