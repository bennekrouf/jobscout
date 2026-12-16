//! Plain text out of job-description markup, shared by every source.

use scraper::{node::Node, ElementRef, Html};

pub fn squash(s: &str) -> String {
    s.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// `html_to_text` for markup held in a string (JSON-LD descriptions).
pub fn markup_to_text(markup: &str) -> String {
    html_to_text(Html::parse_fragment(markup).root_element())
}

/// Readable text from description markup: paragraphs and list items on their
/// own lines, bullets kept, runs of blank lines folded into one.
pub fn html_to_text(root: ElementRef) -> String {
    let mut raw = String::new();
    walk(root, &mut raw);
    fold(&raw)
}

/// The same for a description that is already plain text: `- ` and `* `
/// list markers become bullets.
pub fn plain_to_text(text: &str) -> String {
    let raw: Vec<String> = text
        .lines()
        .map(|l| {
            let l = l.trim_start();
            match l.strip_prefix("- ").or_else(|| l.strip_prefix("* ")) {
                Some(item) => format!("• {item}"),
                None => l.to_string(),
            }
        })
        .collect();
    fold(&raw.join("\n"))
}

/// One squashed line per line, runs of blank lines folded into one.
fn fold(raw: &str) -> String {
    let mut out = String::new();
    let mut blank = true;
    for line in raw.lines().map(squash) {
        if line.is_empty() || line == "•" {
            if !blank {
                out.push('\n');
                blank = true;
            }
        } else {
            out.push_str(&line);
            out.push('\n');
            blank = false;
        }
    }
    out.trim().to_string()
}

fn walk(el: ElementRef, out: &mut String) {
    let name = el.value().name();
    let block = matches!(
        name,
        "p" | "div" | "ul" | "ol" | "h1" | "h2" | "h3" | "h4" | "h5" | "h6" | "section"
    );
    match name {
        "br" => out.push('\n'),
        "li" => out.push_str("\n• "),
        _ if block => out.push_str("\n\n"),
        _ => {}
    }
    for child in el.children() {
        match child.value() {
            Node::Text(t) => out.push_str(&t.replace('\n', " ")),
            Node::Element(_) => {
                if let Some(c) = ElementRef::wrap(child) {
                    walk(c, out);
                }
            }
            _ => {}
        }
    }
    if block {
        out.push_str("\n\n");
    }
}

/// The criterion a source adds to a posting it found expired or closed.
pub const EXPIRED: (&str, &str) = ("Status", "Expired");

/// Whether a page says its ad is over: "Job ad expired" and the like, in
/// the languages of the boards.
pub fn says_expired(page: &str) -> bool {
    let page = page.to_lowercase();
    [
        "job ad expired",
        "no longer accepting applications",
        "annonce expirée",
        "annonce n'est plus disponible",
        "stelleninserat abgelaufen",
        "inserat ist abgelaufen",
    ]
    .iter()
    .any(|p| page.contains(p))
}

pub fn is_expired(d: &crate::model::JobDetail) -> bool {
    d.criteria
        .iter()
        .any(|(k, v)| (k.as_str(), v.as_str()) == EXPIRED)
}

#[cfg(test)]
mod expired_tests {
    use super::*;

    #[test]
    fn spots_expired_wording() {
        assert!(says_expired("<p>Job ad expired</p>"));
        assert!(says_expired("No longer accepting applications"));
        assert!(says_expired("Cette annonce expirée"));
        assert!(!says_expired("Senior Rust developer, apply now"));
    }
}
