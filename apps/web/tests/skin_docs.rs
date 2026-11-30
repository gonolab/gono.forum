//! The optional elements of docs/skins.md ("Optional elements") against the templates: every element a template
//! writes with `data-optional` is documented there, and every element documented there is still in a template. It
//! reads files only, with neither a database nor Redis, so it fails fast when a new optional element lands without
//! its documentation or a removed one leaves it behind (docs/skin-development.md).
use std::path::Path;

use gono_forum_web::project_root;

/// An element as a selector names it: the tag and the classes.
#[derive(Debug)]
struct Element {
    tag: String,
    classes: Vec<String>,
    /// Where it comes from, for the failure message.
    origin: String,
}

impl Element {
    /// Whether `documented` names this element: the same tag, and every class it names is one of this element's.
    fn named_by(&self, documented: &Element) -> bool {
        self.tag == documented.tag
            && documented
                .classes
                .iter()
                .all(|class| self.classes.contains(class))
    }
}

fn templates(dir: &Path, found: &mut Vec<(String, String)>) {
    let mut entries: Vec<_> = std::fs::read_dir(dir)
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .collect();
    entries.sort();
    for path in entries {
        if path.is_dir() {
            templates(&path, found);
        } else if path
            .extension()
            .is_some_and(|extension| extension == "html")
        {
            let text = std::fs::read_to_string(&path).unwrap();
            found.push((path.display().to_string(), text));
        }
    }
}

/// Removes Askama's tags (`{% … %}`, `{{ … }}`, `{# … #}`) and keeps the text between them, so a class written
/// under a condition still counts.
fn without_template_tags(text: &str) -> String {
    let mut out = String::new();
    let mut rest = text;
    while let Some(start) = rest.find(['{']) {
        let after = &rest[start + 1..];
        let close = match after.chars().next() {
            Some('%') => "%}",
            Some('{') => "}}",
            Some('#') => "#}",
            _ => {
                out.push_str(&rest[..=start]);
                rest = after;
                continue;
            }
        };
        out.push_str(&rest[..start]);
        match after.find(close) {
            Some(end) => rest = &after[end + close.len()..],
            None => return out,
        }
    }
    out.push_str(rest);
    out
}

/// Every start tag with a `data-optional` attribute in the templates.
fn optional_in_templates() -> Vec<Element> {
    let mut files = Vec::new();
    templates(&project_root().join("apps/web/templates"), &mut files);
    let mut elements = Vec::new();
    for (path, text) in files {
        let text = without_template_tags(&text);
        let mut rest = text.as_str();
        while let Some(start) = rest.find('<') {
            rest = &rest[start + 1..];
            let Some(end) = rest.find('>') else { break };
            let tag = &rest[..end];
            rest = &rest[end..];
            let name: String = tag
                .chars()
                .take_while(|c| c.is_ascii_alphanumeric())
                .collect();
            if name.is_empty()
                || !tag
                    .split(|c: char| c.is_whitespace())
                    .any(|attribute| attribute == "data-optional")
            {
                continue;
            }
            let classes = tag
                .split_once("class=\"")
                .and_then(|(_, value)| value.split_once('"'))
                .map(|(value, _)| value.split_whitespace().map(str::to_owned).collect())
                .unwrap_or_default();
            elements.push(Element {
                tag: name,
                classes,
                origin: path.clone(),
            });
        }
    }
    elements
}

/// Every selector with `[data-optional]` in a code span of the "Optional elements" section of docs/skins.md, up to
/// the attribute (`span.row-end[data-optional] > a.board-chip` names `span.row-end`); the attribute alone is not one.
fn optional_in_docs() -> Vec<Element> {
    let text = std::fs::read_to_string(project_root().join("docs/skins.md")).unwrap();
    let start = text.find("\n## Optional elements\n").expect("the section");
    let section = &text[start + 1..];
    let section = &section[..section[3..]
        .find("\n## ")
        .map_or(section.len(), |end| end + 3)];
    let mut elements = Vec::new();
    for (i, span) in section.split('`').enumerate() {
        if i % 2 == 0 {
            continue;
        }
        let Some((selector, _)) = span.split_once("[data-optional]") else {
            continue;
        };
        let mut parts = selector.split('.');
        let tag = parts.next().unwrap_or_default().to_owned();
        // The attribute alone (`[data-optional]` in the prose) names no element.
        if tag.is_empty() {
            continue;
        }
        elements.push(Element {
            tag,
            classes: parts.map(str::to_owned).collect(),
            origin: format!("`{span}`"),
        });
    }
    elements
}

#[test]
fn every_optional_element_is_documented_and_every_documented_one_exists() {
    let written = optional_in_templates();
    let documented = optional_in_docs();
    assert!(written.len() > 40, "{written:?}");
    assert!(documented.len() > 40, "{documented:?}");
    let undocumented: Vec<String> = written
        .iter()
        .filter(|element| !documented.iter().any(|named| element.named_by(named)))
        .map(|element| {
            format!(
                "{}.{} in {}",
                element.tag,
                element.classes.join("."),
                element.origin
            )
        })
        .collect();
    assert!(
        undocumented.is_empty(),
        "optional elements missing from docs/skins.md, \"Optional elements\": {undocumented:#?}"
    );
    let gone: Vec<&str> = documented
        .iter()
        .filter(|named| !written.iter().any(|element| element.named_by(named)))
        .map(|named| named.origin.as_str())
        .collect();
    assert!(
        gone.is_empty(),
        "docs/skins.md, \"Optional elements\", names elements no template writes: {gone:#?}"
    );
}

#[test]
fn askama_tags_are_left_out_and_their_text_kept() {
    assert_eq!(
        without_template_tags(
            "<div class=\"a{% if b %} c{% endif %}\" data-optional>{{ x }}{# note #}</div>"
        ),
        "<div class=\"a c\" data-optional></div>"
    );
}
