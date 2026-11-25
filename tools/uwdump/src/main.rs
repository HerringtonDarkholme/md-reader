use unicode_segmentation::UnicodeSegmentation;
use unicode_width::UnicodeWidthChar;
fn ranges(pred: impl Fn(char) -> u8) -> Vec<(u32, u32, u8)> {
    let mut out: Vec<(u32, u32, u8)> = Vec::new();
    for cp in 0..=0x10FFFFu32 {
        let Some(c) = char::from_u32(cp) else { continue };
        let v = pred(c);
        if let Some(last) = out.last_mut() {
            if last.2 == v && last.1 + 1 == cp { last.1 = cp; continue; }
            if last.2 == v && (0xD800..=0xDFFF).contains(&(last.1 + 1)) && cp == 0xE000 { last.1 = cp; continue; }
        }
        out.push((cp, cp, v));
    }
    out
}
fn emit(name: &str, rs: &[(u32, u32, u8)], skip: u8) {
    let rs: Vec<_> = rs.iter().filter(|r| r.2 != skip).collect();
    println!("fn {name}() -> List[(u32, u32, u8)]:");
    print!("    [");
    for (i, r) in rs.iter().enumerate() {
        if i % 6 == 0 { print!("\n        "); }
        print!("({}, {}, {}), ", r.0, r.1, r.2);
    }
    println!("\n    ]\n");
}
fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if !args.is_empty() {
        use unicode_width::UnicodeWidthStr;
        for p in args { let t = std::fs::read_to_string(p).unwrap(); for g in t.graphemes(true) { if g != "\n" { println!("{:?} {}", g, g.width()); } } }
        return;
    }
    // width: 0, 1, 2 (None -> 0 for controls)
    let w = ranges(|c| c.width().unwrap_or(0) as u8);
    emit("width_table", &w, 1);
    // grapheme class: 1 = extend-like (joins after a base), 2 = extended pictographic, 3 = regional indicator
    let g = ranges(|c| {
        if ('\u{1F1E6}'..='\u{1F1FF}').contains(&c) { return 3; }
        let s = format!("a{c}");
        if s.graphemes(true).count() == 1 { return 1; }
        let s = format!("\u{1F600}\u{200D}{c}");
        if s.graphemes(true).count() == 1 { return 2; }
        0
    });
    emit("grapheme_table", &g, 0);
}
