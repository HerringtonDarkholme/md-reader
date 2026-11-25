//! Dump syntect 5.3 data for the hd highlighter port (src/highlight).
//!   syntectdump blocks DIR FILE.md...    write each fenced block to DIR/NNN.LANG ("_" for no language)
//!   syntectdump regions THEME DIR         print syntect's regions for every block in DIR
//!   syntectdump scopes LANG FILE          print each region's scope stack (for writing lexers)
//!   syntectdump table KINDS_FILE          print hd source: per-theme style for each kind's scope stack
//!   syntectdump resolve LANG...           print the syntax name Leaf's resolve_syntax picks
use std::fs;
use syntect::easy::HighlightLines;
use syntect::highlighting::{FontStyle, Highlighter, Style, ThemeSet};
use syntect::parsing::{ParseState, Scope, ScopeStack, SyntaxReference, SyntaxSet};
use syntect::util::LinesWithEndings;

const THEMES: &[&str] = &[
    "base16-ocean.dark",
    "base16-ocean.light",
    "InspiredGitHub",
    "Solarized (dark)",
    "Solarized (light)",
];

/// Leaf's `resolve_syntax` (src/markdown/syntax.rs), verbatim.
fn resolve_syntax<'a>(lang: &str, ss: &'a SyntaxSet) -> &'a SyntaxReference {
    let raw = lang.trim();
    let normalized = raw
        .split(|c: char| c.is_whitespace() || c == ',' || c == '{')
        .next()
        .unwrap_or("")
        .trim()
        .to_ascii_lowercase();
    let aliases: &[&str] = match normalized.as_str() {
        "ts" | "typescript" => &["JavaScript", "js", "javascript", "TypeScript", "ts", "typescript"],
        "tsx" => &["JSX", "jsx", "JavaScript", "js", "typescriptreact", "tsx"],
        "js" | "javascript" => &["JavaScript", "js", "javascript"],
        "jsx" => &["JSX", "jsx", "JavaScript React", "JavaScript", "js"],
        "shell" | "bash" | "sh" | "zsh" => &["Bourne Again Shell (bash)", "bash", "sh"],
        "py" | "python" => &["Python", "py", "python"],
        "c" => &["C", "c"],
        "cpp" | "cxx" | "cc" | "c++" => &["C++", "cpp", "cxx", "cc"],
        "json" | "json5" => &["JSON", "json"],
        "toml" => &["TOML", "toml", "YAML", "yml", "yaml"],
        "java" => &["Java", "java"],
        "kt" | "kotlin" => &["Kotlin", "kt", "kotlin", "Java", "java"],
        "ps1" | "powershell" | "pwsh" => &["PowerShell", "ps1", "powershell", "bash", "sh"],
        "docker" | "dockerfile" => &["Dockerfile", "dockerfile", "bash", "sh"],
        "yml" | "yaml" => &["YAML", "yml", "yaml"],
        "rs" | "rust" => &["Rust", "rs", "rust"],
        _ => &[],
    };
    if matches!(normalized.as_str(), "php" | "php3" | "php4" | "php5" | "php7" | "phtml") {
        if let Some(s) = ss.find_syntax_by_name("PHP Source") {
            return s;
        }
    }
    ss.find_syntax_by_token(raw)
        .or_else(|| ss.find_syntax_by_extension(raw))
        .or_else(|| ss.find_syntax_by_token(&normalized))
        .or_else(|| ss.find_syntax_by_extension(&normalized))
        .or_else(|| {
            aliases.iter().find_map(|a| {
                ss.find_syntax_by_token(a)
                    .or_else(|| ss.find_syntax_by_extension(a))
                    .or_else(|| ss.find_syntax_by_name(a))
            })
        })
        .unwrap_or_else(|| ss.find_syntax_plain_text())
}

fn esc(s: &str) -> String {
    s.replace('\\', "\\\\").replace('\t', "\\t").replace('\n', "\\n")
}

fn flags(f: FontStyle) -> u8 {
    (f.contains(FontStyle::BOLD) as u8)
        | ((f.contains(FontStyle::ITALIC) as u8) << 1)
        | ((f.contains(FontStyle::UNDERLINE) as u8) << 2)
}

fn seg(st: &Style, text: &str) -> String {
    format!(
        "{:02x}{:02x}{:02x}:{}:{}",
        st.foreground.r,
        st.foreground.g,
        st.foreground.b,
        flags(st.font_style),
        esc(text)
    )
}

/// Fenced code blocks, close enough to pulldown-cmark for a test corpus.
fn fences(md: &str) -> Vec<(String, String)> {
    let mut out = Vec::new();
    let mut lines = md.lines();
    while let Some(line) = lines.next() {
        let t = line.trim_start();
        let indent = line.len() - t.len();
        let ch = if t.starts_with("```") {
            '`'
        } else if t.starts_with("~~~") {
            '~'
        } else {
            continue;
        };
        if indent > 3 {
            continue;
        }
        let n = t.chars().take_while(|c| *c == ch).count();
        let info = t[n..].trim().to_string();
        if ch == '`' && info.contains('`') {
            continue;
        }
        let mut body = String::new();
        for l in lines.by_ref() {
            let lt = l.trim_start();
            if lt.chars().take_while(|c| *c == ch).count() >= n
                && lt.trim_start_matches(ch).trim().is_empty()
            {
                break;
            }
            let strip = l.len() - l.trim_start_matches(' ').len();
            body.push_str(&l[strip.min(indent)..]);
            body.push('\n');
        }
        out.push((info, body));
    }
    out
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let ss = SyntaxSet::load_defaults_newlines();
    let ts = ThemeSet::load_defaults();
    match args[1].as_str() {
        "blocks" => {
            let dir = &args[2];
            fs::create_dir_all(dir).unwrap();
            let mut i = 0;
            for f in &args[3..] {
                for (info, body) in fences(&fs::read_to_string(f).unwrap()) {
                    let lang = info.split_whitespace().next().unwrap_or("").to_string();
                    if lang == "mermaid" || lang == "latex" || lang == "tex" {
                        continue;
                    }
                    let name = if lang.is_empty() { "_".to_string() } else { lang.replace('/', "_") };
                    fs::write(format!("{dir}/{i:03}.{name}"), body).unwrap();
                    i += 1;
                }
            }
        }
        "regions" => {
            let theme = &ts.themes[&args[2]];
            let mut entries: Vec<_> = fs::read_dir(&args[3]).unwrap().map(|e| e.unwrap().path()).collect();
            entries.sort();
            for p in entries {
                let name = p.file_name().unwrap().to_str().unwrap().to_string();
                let lang = name.split_once('.').map(|x| x.1).unwrap_or("");
                let lang = if lang == "_" { "" } else { lang };
                let code = fs::read_to_string(&p).unwrap();
                let syntax = resolve_syntax(lang, &ss);
                let mut hl = HighlightLines::new(syntax, theme);
                for (n, line) in LinesWithEndings::from(&code).enumerate() {
                    let regions = hl.highlight_line(line, &ss).unwrap_or_default();
                    let segs: Vec<String> = regions
                        .iter()
                        .filter_map(|(st, t)| {
                            let t = t.trim_end_matches('\n');
                            if t.is_empty() { None } else { Some(seg(st, t)) }
                        })
                        .collect();
                    println!("{name}\t{n}\t{}", segs.join("\t"));
                }
            }
        }
        "scopes" => {
            let syntax = resolve_syntax(&args[2], &ss);
            let code = fs::read_to_string(&args[3]).unwrap();
            let mut ps = ParseState::new(syntax);
            let mut stack = ScopeStack::new();
            for line in LinesWithEndings::from(&code) {
                let ops = ps.parse_line(line, &ss).unwrap();
                let mut last = 0;
                let emit = |stack: &ScopeStack, a: usize, b: usize| {
                    if b > a {
                        println!("{:?}\t{}", esc(&line[a..b]), stack);
                    }
                };
                for (pos, op) in ops {
                    emit(&stack, last, pos);
                    last = pos;
                    stack.apply(&op).unwrap();
                }
                emit(&stack, last, line.len());
                println!("----");
            }
        }
        "table" => {
            // KINDS_FILE: "kind_name<TAB>scope scope scope" per line.
            let kinds = fs::read_to_string(&args[2]).unwrap();
            let kinds: Vec<(String, Vec<Scope>)> = kinds
                .lines()
                .filter(|l| !l.trim().is_empty() && !l.starts_with('#'))
                .map(|l| {
                    let (k, s) = l.split_once('\t').unwrap();
                    (k.to_string(), s.split_whitespace().map(|x| Scope::new(x).unwrap()).collect())
                })
                .collect();
            println!("# Generated by tools/syntectdump `table` from syntect 5.3's default themes.");
            println!("# Entry: (r, g, b, font flags: 1 bold, 2 italic, 4 underline); index 0 is the default.\n");
            for (ti, tname) in THEMES.iter().enumerate() {
                let h = Highlighter::new(&ts.themes[*tname]);
                println!("## {tname}");
                println!("pub fn theme_{ti}() -> List[(u8, u8, u8, u8)]:");
                println!("    [");
                let d = h.get_default();
                println!(
                    "        ({}, {}, {}, {}),  # default",
                    d.foreground.r, d.foreground.g, d.foreground.b, flags(d.font_style)
                );
                for (k, stack) in &kinds {
                    let st = h.style_for_stack(stack);
                    println!(
                        "        ({}, {}, {}, {}),  # {k}",
                        st.foreground.r, st.foreground.g, st.foreground.b, flags(st.font_style)
                    );
                }
                println!("    ]\n");
            }
        }
        "styled" => {
            // Every region of every block: name, line, text, scope stack, then its style in each theme.
            let hs: Vec<Highlighter> = THEMES.iter().map(|t| Highlighter::new(&ts.themes[*t])).collect();
            let mut entries: Vec<_> = fs::read_dir(&args[2]).unwrap().map(|e| e.unwrap().path()).collect();
            entries.sort();
            for p in entries {
                let name = p.file_name().unwrap().to_str().unwrap().to_string();
                let lang = name.split_once('.').map(|x| x.1).unwrap_or("");
                let lang = if lang == "_" { "" } else { lang };
                let code = fs::read_to_string(&p).unwrap();
                let mut ps = ParseState::new(resolve_syntax(lang, &ss));
                let mut stack = ScopeStack::new();
                for (n, line) in LinesWithEndings::from(&code).enumerate() {
                    let ops = ps.parse_line(line, &ss).unwrap();
                    let mut last = 0;
                    let emit = |stack: &ScopeStack, a: usize, b: usize| {
                        let text = line[a..b].trim_end_matches('\n');
                        if text.is_empty() {
                            return;
                        }
                        let styles: Vec<String> = hs
                            .iter()
                            .map(|h| {
                                let st = h.style_for_stack(stack.as_slice());
                                format!("{:02x}{:02x}{:02x}:{}", st.foreground.r, st.foreground.g, st.foreground.b, flags(st.font_style))
                            })
                            .collect();
                        println!("{name}\t{n}\t{}\t{}\t{}", esc(text), stack, styles.join(" "));
                    };
                    for (pos, op) in ops {
                        emit(&stack, last, pos);
                        last = pos;
                        stack.apply(&op).unwrap();
                    }
                    emit(&stack, last, line.len());
                }
            }
        }
        "themes" => {
            // hd source: every default theme as data. One `Rule` per selector, in theme order.
            let mut names: Vec<&String> = ts.themes.keys().collect();
            names.sort();
            println!("# Generated by tools/syntectdump `themes` from syntect 5.3's default themes.");
            println!("# A color is 0xRRGGBB, or -1 when the rule does not set it; so is a font style");
            println!("# (1 bold, 2 italic, 4 underline).\n");
            println!("use super.scopes.{{Rule, ThemeData}}\n");
            println!("pub fn theme_names() -> List[string]:");
            println!("    [{}]\n", names.iter().map(|n| format!("{:?}", n)).collect::<Vec<_>>().join(", "));
            for (ti, name) in names.iter().enumerate() {
                let theme = &ts.themes[*name];
                let fg = theme.settings.foreground.map(|c| ((c.r as i64) << 16) | ((c.g as i64) << 8) | c.b as i64).unwrap_or(0);
                println!("## {name}");
                println!("pub fn theme_{ti}() -> ThemeData:");
                println!("    ThemeData {{");
                println!("        name: {:?},", name);
                println!("        foreground: {fg},");
                println!("        rules: [");
                for item in &theme.scopes {
                    let fg = item.style.foreground.map(|c| ((c.r as i64) << 16) | ((c.g as i64) << 8) | c.b as i64).unwrap_or(-1);
                    let fs = item.style.font_style.map(|f| flags(f) as i64).unwrap_or(-1);
                    for sel in &item.scope.selectors {
                        let path: Vec<String> = sel.path.as_slice().iter().map(|s| format!("{:?}", s.build_string())).collect();
                        let excludes: Vec<String> = sel
                            .excludes
                            .iter()
                            .map(|e| format!("[{}]", e.as_slice().iter().map(|s| format!("{:?}", s.build_string())).collect::<Vec<_>>().join(", ")))
                            .collect();
                        println!(
                            "            Rule {{ path: [{}], excludes: [{}], fg: {fg}, font: {fs} }},",
                            path.join(", "),
                            excludes.join(", ")
                        );
                    }
                }
                println!("        ],");
                println!("    }}\n");
            }
        }
        "rules" => {
            let theme = &ts.themes[&args[2]];
            for item in &theme.scopes {
                let sels: Vec<String> = item
                    .scope
                    .selectors
                    .iter()
                    .map(|s| {
                        let mut t = format!("{}", s.path);
                        for e in &s.excludes {
                            t.push_str(&format!(" - {e}"));
                        }
                        t
                    })
                    .collect();
                let fg = item.style.foreground.map(|c| format!("{:02x}{:02x}{:02x}", c.r, c.g, c.b)).unwrap_or("-".into());
                let fs = item.style.font_style.map(flags).map(|f| f.to_string()).unwrap_or("-".into());
                println!("{fg}:{fs}\t{}", sels.join(", "));
            }
        }
        "syntaxes" => {
            // hd source: every syntax in syntect's search order (reverse), with its extensions.
            println!("# Generated by tools/syntectdump `syntaxes`: syntect 5.3 default syntaxes,");
            println!("# in the reverse order its find_syntax_* functions search.\n");
            println!("pub fn syntax_table() -> List[(string, List[string])]:");
            println!("    [");
            for s in ss.syntaxes().iter().rev() {
                let exts: Vec<String> = s.file_extensions.iter().map(|e| format!("{:?}", e)).collect();
                println!("        ({:?}, [{}]),", s.name, exts.join(", "));
            }
            println!("    ]");
        }
        "resolve" => {
            for l in &args[2..] {
                println!("{l}\t{}", resolve_syntax(l, &ss).name);
            }
        }
        _ => panic!("unknown command"),
    }
}
