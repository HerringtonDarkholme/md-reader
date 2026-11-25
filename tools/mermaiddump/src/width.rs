use unicode_segmentation::UnicodeSegmentation;
use unicode_width::UnicodeWidthStr;
const TAB_STOP: usize = 4;

pub(crate) fn truncate_display_width(text: &str, max_width: usize) -> String {
    if display_width(text) <= max_width {
        return text.to_string();
    }
    if max_width == 0 {
        return String::new();
    }

    let mut out = String::new();
    let mut used = 0;
    for (cluster, cluster_w) in iter_cluster_widths(text) {
        if used + cluster_w > max_width.saturating_sub(1) {
            break;
        }
        out.push_str(cluster);
        used += cluster_w;
    }
    out.push('\u{2026}');
    out
}

pub(crate) fn iter_cluster_widths(text: &str) -> impl Iterator<Item = (&str, usize)> {
    text.graphemes(true).map(|g| (g, UnicodeWidthStr::width(g)))
}

pub(crate) fn display_width(text: &str) -> usize {
    let mut width = 0;
    let mut parts = text.split('\t').peekable();
    while let Some(segment) = parts.next() {
        width += UnicodeWidthStr::width(segment);
        if parts.peek().is_some() {
            width += TAB_STOP - (width % TAB_STOP);
        }
    }
    width
}

