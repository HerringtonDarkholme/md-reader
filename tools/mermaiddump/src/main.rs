// Oracle for src/mermaid: for each NUL-separated diagram, writes the raw
// mmdflux text render and Leaf's mermaid::render at several widths, as
// NUL-separated records "raw\x1Fw80\x1Fw60\x1Fw40\x1Fw30" (None = "<NONE>").
mod mermaid;
mod width;

use std::io::{Read, Write};

const WIDTHS: [usize; 4] = [80, 60, 40, 30];

fn show(value: Option<String>) -> String {
    value.unwrap_or_else(|| "<NONE>".to_string())
}

fn main() {
    let path = std::env::args().nth(1).expect("usage: mermaiddump INPUTS");
    let mut bytes = Vec::new();
    std::fs::File::open(path).unwrap().read_to_end(&mut bytes).unwrap();
    let text = String::from_utf8(bytes).unwrap();
    std::panic::set_hook(Box::new(|_| {}));
    let mut out: Vec<String> = Vec::new();
    for input in text.split('\0') {
        let owned = input.to_string();
        let record = std::panic::catch_unwind(move || {
            let raw = mmdflux::render_diagram(
                owned.trim(),
                mmdflux::OutputFormat::Text,
                &mmdflux::RenderConfig::default(),
            )
            .ok();
            let mut fields = vec![show(raw)];
            for w in WIDTHS {
                fields.push(show(mermaid::render(&owned, w)));
            }
            fields.join("\x1F")
        });
        out.push(record.unwrap_or_else(|_| "<PANIC>".to_string()));
    }
    std::io::stdout().write_all(out.join("\0").as_bytes()).unwrap();
}
