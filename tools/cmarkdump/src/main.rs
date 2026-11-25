// Prints pulldown-cmark 0.12.2 events with Leaf's options, one per line:
//   START..END<TAB>EVENT
// Event text is escaped: \ -> \\, newline -> \n, tab -> \t, CR -> \r.
// With several file arguments, each file's dump is preceded by "== PATH".
use pulldown_cmark::{Alignment, BlockQuoteKind, CodeBlockKind, Event, LinkType, Options, Parser, Tag, TagEnd};

fn esc(s: &str) -> String {
    let mut o = String::new();
    for c in s.chars() {
        match c {
            '\\' => o.push_str("\\\\"),
            '\n' => o.push_str("\\n"),
            '\t' => o.push_str("\\t"),
            '\r' => o.push_str("\\r"),
            c => o.push(c),
        }
    }
    o
}

fn lt(t: LinkType) -> &'static str {
    match t {
        LinkType::Inline => "Inline",
        LinkType::Reference => "Reference",
        LinkType::ReferenceUnknown => "ReferenceUnknown",
        LinkType::Collapsed => "Collapsed",
        LinkType::CollapsedUnknown => "CollapsedUnknown",
        LinkType::Shortcut => "Shortcut",
        LinkType::ShortcutUnknown => "ShortcutUnknown",
        LinkType::Autolink => "Autolink",
        LinkType::Email => "Email",
    }
}

fn bq(k: Option<BlockQuoteKind>) -> &'static str {
    match k {
        None => "-",
        Some(BlockQuoteKind::Note) => "Note",
        Some(BlockQuoteKind::Tip) => "Tip",
        Some(BlockQuoteKind::Important) => "Important",
        Some(BlockQuoteKind::Warning) => "Warning",
        Some(BlockQuoteKind::Caution) => "Caution",
    }
}

fn tag(t: &Tag) -> String {
    match t {
        Tag::Paragraph => "Paragraph".into(),
        Tag::Heading { level, id, classes, .. } => format!(
            "Heading({}|{}|{})",
            *level as u8,
            id.as_deref().map(esc).unwrap_or_else(|| "-".into()),
            classes.iter().map(|c| esc(c)).collect::<Vec<_>>().join(",")
        ),
        Tag::BlockQuote(k) => format!("BlockQuote({})", bq(*k)),
        Tag::CodeBlock(CodeBlockKind::Indented) => "CodeBlock(indented)".into(),
        Tag::CodeBlock(CodeBlockKind::Fenced(i)) => format!("CodeBlock(fenced|{})", esc(i)),
        Tag::HtmlBlock => "HtmlBlock".into(),
        Tag::List(s) => format!(
            "List({})",
            s.map(|n| n.to_string()).unwrap_or_else(|| "-".into())
        ),
        Tag::Item => "Item".into(),
        Tag::FootnoteDefinition(l) => format!("FootnoteDefinition({})", esc(l)),
        Tag::DefinitionList => "DefinitionList".into(),
        Tag::DefinitionListTitle => "DefinitionListTitle".into(),
        Tag::DefinitionListDefinition => "DefinitionListDefinition".into(),
        Tag::Table(a) => format!(
            "Table({})",
            a.iter()
                .map(|x| match x {
                    Alignment::None => "N",
                    Alignment::Left => "L",
                    Alignment::Center => "C",
                    Alignment::Right => "R",
                })
                .collect::<Vec<_>>()
                .join("")
        ),
        Tag::TableHead => "TableHead".into(),
        Tag::TableRow => "TableRow".into(),
        Tag::TableCell => "TableCell".into(),
        Tag::Emphasis => "Emphasis".into(),
        Tag::Strong => "Strong".into(),
        Tag::Strikethrough => "Strikethrough".into(),
        Tag::Link { link_type, dest_url, title, id } => format!(
            "Link({}|{}|{}|{})",
            lt(*link_type),
            esc(dest_url),
            esc(title),
            esc(id)
        ),
        Tag::Image { link_type, dest_url, title, id } => format!(
            "Image({}|{}|{}|{})",
            lt(*link_type),
            esc(dest_url),
            esc(title),
            esc(id)
        ),
        Tag::MetadataBlock(_) => "MetadataBlock".into(),
    }
}

fn tagend(t: &TagEnd) -> String {
    match t {
        TagEnd::Heading(l) => format!("Heading({})", *l as u8),
        TagEnd::List(o) => format!("List({})", o),
        TagEnd::BlockQuote(k) => format!("BlockQuote({})", bq(*k)),
        other => format!("{:?}", other),
    }
}

fn dump(src: &str) {
    let opts = Options::all()
        - Options::ENABLE_YAML_STYLE_METADATA_BLOCKS
        - Options::ENABLE_PLUSES_DELIMITED_METADATA_BLOCKS;
    for (ev, r) in Parser::new_ext(src, opts).into_offset_iter() {
        let s = match &ev {
            Event::Start(t) => format!("Start({})", tag(t)),
            Event::End(t) => format!("End({})", tagend(t)),
            Event::Text(t) => format!("Text({})", esc(t)),
            Event::Code(t) => format!("Code({})", esc(t)),
            Event::InlineMath(t) => format!("InlineMath({})", esc(t)),
            Event::DisplayMath(t) => format!("DisplayMath({})", esc(t)),
            Event::Html(t) => format!("Html({})", esc(t)),
            Event::InlineHtml(t) => format!("InlineHtml({})", esc(t)),
            Event::FootnoteReference(t) => format!("FootnoteReference({})", esc(t)),
            Event::SoftBreak => "SoftBreak".into(),
            Event::HardBreak => "HardBreak".into(),
            Event::Rule => "Rule".into(),
            Event::TaskListMarker(b) => format!("TaskListMarker({})", b),
        };
        println!("{}..{}\t{}", r.start, r.end, s);
    }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.len() == 1 {
        let src = std::fs::read_to_string(&args[0]).expect("read");
        dump(&src);
        return;
    }
    for path in &args {
        println!("== {}", path);
        let src = std::fs::read_to_string(path).expect("read");
        dump(&src);
    }
}
