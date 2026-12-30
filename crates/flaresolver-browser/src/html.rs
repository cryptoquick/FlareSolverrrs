//! Small HTML tree + descendant CSS matching for the Python selector set.

#[derive(Debug, Clone)]
pub struct Element {
    pub tag: String,
    pub id: Option<String>,
    pub classes: Vec<String>,
    pub attrs: Vec<(String, String)>,
    pub children: Vec<Node>,
}

#[derive(Debug, Clone)]
pub enum Node {
    Elem(Element),
    Text(String),
}

#[derive(Debug, Clone)]
struct Compound {
    tag: Option<String>,
    id: Option<String>,
    classes: Vec<String>,
    attrs: Vec<(String, String)>,
}

const VOID: &[&str] = &[
    "area", "base", "br", "col", "embed", "hr", "img", "input", "link", "meta", "param", "source",
    "track", "wbr",
];

pub fn parse_document(html: &str) -> Element {
    let mut root = Element {
        tag: "#document".into(),
        id: None,
        classes: Vec::new(),
        attrs: Vec::new(),
        children: Vec::new(),
    };
    parse_into(&mut root, html);
    root
}

pub fn document_title(html: &str) -> String {
    if let Some(t) = title_from_tags(html) {
        return t;
    }
    let root = parse_document(html);
    collect_tag_text(&root, "title").trim().to_string()
}

fn title_from_tags(html: &str) -> Option<String> {
    let bytes = html.as_bytes();
    let mut i = 0;
    while i + 6 < bytes.len() {
        if bytes[i] == b'<' && eq_ci(&bytes[i + 1..], b"title") {
            let mut j = i + 6;
            while j < bytes.len() && bytes[j] != b'>' {
                j += 1;
            }
            if j >= bytes.len() {
                return None;
            }
            let start = j + 1;
            if let Some(rel) = find_ci_bytes(&bytes[start..], b"</title>") {
                return Some(html[start..start + rel].trim().to_string());
            }
            return None;
        }
        i += 1;
    }
    None
}

pub fn html_has_selector(html: &str, selector: &str) -> bool {
    let root = parse_document(html);
    query(&root, selector)
}

fn parse_into(root: &mut Element, html: &str) {
    let bytes = html.as_bytes();
    let mut i = 0;
    let mut stack: Vec<Element> = Vec::new();
    stack.push(Element {
        tag: "#fragment".into(),
        id: None,
        classes: Vec::new(),
        attrs: Vec::new(),
        children: Vec::new(),
    });

    while i < bytes.len() {
        if bytes[i] == b'<' {
            if starts_ci(&bytes[i..], b"<!--") {
                i += 4;
                if let Some(rel) = find_ci_bytes(&bytes[i..], b"-->") {
                    i += rel + 3;
                } else {
                    break;
                }
                continue;
            }
            if starts_ci(&bytes[i..], b"<!doctype") || starts_ci(&bytes[i..], b"<?") {
                if let Some(rel) = find_byte(&bytes[i..], b'>') {
                    i += rel + 1;
                } else {
                    break;
                }
                continue;
            }
            if starts_ci(&bytes[i..], b"</") {
                let (name, next) = parse_end_tag(&bytes[i..]);
                i += next;
                close_tag(&mut stack, &name);
                continue;
            }
            let (elem, next, self_close) = parse_start_tag(&html[i..]);
            i += next;
            let tag = elem.tag.clone();
            let raw_text_tag = tag == "script" || tag == "style";
            if self_close || VOID.contains(&tag.as_str()) {
                stack.last_mut().unwrap().children.push(Node::Elem(elem));
                continue;
            }
            if raw_text_tag {
                let close = format!("</{tag}>");
                if let Some(rel) = find_ci_bytes(&bytes[i..], close.as_bytes()) {
                    let text = html[i..i + rel].to_string();
                    let mut e = elem;
                    e.children.push(Node::Text(text));
                    stack.last_mut().unwrap().children.push(Node::Elem(e));
                    i += rel + close.len();
                } else {
                    stack.last_mut().unwrap().children.push(Node::Elem(elem));
                }
                continue;
            }
            stack.push(elem);
        } else {
            let start = i;
            while i < bytes.len() && bytes[i] != b'<' {
                i += 1;
            }
            let text = html[start..i].to_string();
            if !text.is_empty() {
                stack.last_mut().unwrap().children.push(Node::Text(text));
            }
        }
    }

    while stack.len() > 1 {
        let finished = stack.pop().unwrap();
        stack
            .last_mut()
            .unwrap()
            .children
            .push(Node::Elem(finished));
    }
    root.children = stack.pop().unwrap().children;
}

fn close_tag(stack: &mut Vec<Element>, name: &str) {
    if name.is_empty() {
        return;
    }
    if let Some(idx) = stack.iter().rposition(|e| e.tag == name) {
        if idx == 0 {
            return;
        }
        while stack.len() - 1 > idx {
            let finished = stack.pop().unwrap();
            stack
                .last_mut()
                .unwrap()
                .children
                .push(Node::Elem(finished));
        }
        let finished = stack.pop().unwrap();
        stack
            .last_mut()
            .unwrap()
            .children
            .push(Node::Elem(finished));
    }
}

fn parse_end_tag(rest: &[u8]) -> (String, usize) {
    let mut i = 2;
    while i < rest.len() && is_ws(rest[i]) {
        i += 1;
    }
    let start = i;
    while i < rest.len() && is_ident(rest[i]) {
        i += 1;
    }
    let name = String::from_utf8_lossy(&rest[start..i]).to_ascii_lowercase();
    while i < rest.len() && rest[i] != b'>' {
        i += 1;
    }
    if i < rest.len() {
        i += 1;
    }
    (name, i)
}

fn parse_start_tag(rest: &str) -> (Element, usize, bool) {
    let bytes = rest.as_bytes();
    let mut i = 1;
    while i < bytes.len() && is_ws(bytes[i]) {
        i += 1;
    }
    let name_start = i;
    while i < bytes.len() && is_ident(bytes[i]) {
        i += 1;
    }
    let tag = rest[name_start..i].to_ascii_lowercase();
    let mut attrs: Vec<(String, String)> = Vec::new();
    loop {
        while i < bytes.len() && is_ws(bytes[i]) {
            i += 1;
        }
        if i >= bytes.len() {
            break;
        }
        if bytes[i] == b'>' {
            i += 1;
            return (element_from(tag, attrs), i, false);
        }
        if bytes[i] == b'/' && i + 1 < bytes.len() && bytes[i + 1] == b'>' {
            return (element_from(tag, attrs), i + 2, true);
        }
        let (attr, next, ended, self_close) = parse_attr(&rest[i..]);
        i += next;
        if let Some(a) = attr {
            attrs.push(a);
        }
        if ended {
            return (element_from(tag, attrs), i, self_close);
        }
    }
    (element_from(tag, attrs), i, false)
}

fn parse_attr(rest: &str) -> (Option<(String, String)>, usize, bool, bool) {
    let bytes = rest.as_bytes();
    let mut i = 0;
    while i < bytes.len() && is_ws(bytes[i]) {
        i += 1;
    }
    if i >= bytes.len() {
        return (None, i, true, false);
    }
    if bytes[i] == b'>' {
        return (None, i + 1, true, false);
    }
    if bytes[i] == b'/' && i + 1 < bytes.len() && bytes[i + 1] == b'>' {
        return (None, i + 2, true, true);
    }
    let name_start = i;
    while i < bytes.len() && is_attr_name(bytes[i]) {
        i += 1;
    }
    if i == name_start {
        return (None, i + 1, false, false);
    }
    let name = rest[name_start..i].to_ascii_lowercase();
    while i < bytes.len() && is_ws(bytes[i]) {
        i += 1;
    }
    if i >= bytes.len() || bytes[i] != b'=' {
        return (Some((name, String::new())), i, false, false);
    }
    i += 1;
    while i < bytes.len() && is_ws(bytes[i]) {
        i += 1;
    }
    if i >= bytes.len() {
        return (Some((name, String::new())), i, true, false);
    }
    let value = if bytes[i] == b'"' || bytes[i] == b'\'' {
        let q = bytes[i];
        i += 1;
        let vstart = i;
        while i < bytes.len() && bytes[i] != q {
            i += 1;
        }
        let v = rest[vstart..i].to_string();
        if i < bytes.len() {
            i += 1;
        }
        v
    } else {
        let vstart = i;
        while i < bytes.len() && !is_ws(bytes[i]) && bytes[i] != b'>' && bytes[i] != b'/' {
            i += 1;
        }
        rest[vstart..i].to_string()
    };
    (Some((name, value)), i, false, false)
}

fn element_from(tag: String, attrs: Vec<(String, String)>) -> Element {
    let mut id = None;
    let mut classes = Vec::new();
    for (k, v) in &attrs {
        if k == "id" {
            id = Some(v.clone());
        } else if k == "class" {
            classes = v.split_whitespace().map(|s| s.to_string()).collect();
        }
    }
    Element {
        tag,
        id,
        classes,
        attrs,
        children: Vec::new(),
    }
}

fn collect_tag_text(elem: &Element, tag: &str) -> String {
    if elem.tag == tag {
        return text_of(elem);
    }
    let mut out = String::new();
    for child in &elem.children {
        if let Node::Elem(e) = child {
            out.push_str(&collect_tag_text(e, tag));
        }
    }
    out
}

fn text_of(elem: &Element) -> String {
    let mut out = String::new();
    for child in &elem.children {
        match child {
            Node::Text(t) => out.push_str(t),
            Node::Elem(e) => out.push_str(&text_of(e)),
        }
    }
    out
}

pub fn query(root: &Element, selector: &str) -> bool {
    let compounds = parse_selector(selector);
    if compounds.is_empty() {
        return false;
    }
    walk_match(root, &compounds)
}

fn walk_match(elem: &Element, compounds: &[Compound]) -> bool {
    if match_from(elem, compounds) {
        return true;
    }
    for child in &elem.children {
        if let Node::Elem(e) = child {
            if walk_match(e, compounds) {
                return true;
            }
        }
    }
    false
}

fn match_from(elem: &Element, compounds: &[Compound]) -> bool {
    if compounds.is_empty() {
        return true;
    }
    if !matches_compound(elem, &compounds[0]) {
        return false;
    }
    if compounds.len() == 1 {
        return true;
    }
    descendant_match(elem, &compounds[1..])
}

fn descendant_match(elem: &Element, compounds: &[Compound]) -> bool {
    for child in &elem.children {
        if let Node::Elem(e) = child {
            if match_from(e, compounds) {
                return true;
            }
            if descendant_match(e, compounds) {
                return true;
            }
        }
    }
    false
}

fn matches_compound(elem: &Element, c: &Compound) -> bool {
    if let Some(tag) = &c.tag {
        if &elem.tag != tag {
            return false;
        }
    }
    if let Some(id) = &c.id {
        if elem.id.as_deref() != Some(id.as_str()) {
            return false;
        }
    }
    for class in &c.classes {
        if !elem.classes.iter().any(|x| x == class) {
            return false;
        }
    }
    for (k, v) in &c.attrs {
        let found = elem.attrs.iter().any(|(ak, av)| ak == k && av == v);
        if !found {
            return false;
        }
    }
    true
}

fn parse_selector(selector: &str) -> Vec<Compound> {
    selector.split_whitespace().map(parse_compound).collect()
}

fn parse_compound(s: &str) -> Compound {
    let bytes = s.as_bytes();
    let mut i = 0;
    let mut tag = None;
    if i < bytes.len() && is_ident(bytes[i]) {
        let start = i;
        while i < bytes.len() && is_ident(bytes[i]) {
            i += 1;
        }
        tag = Some(s[start..i].to_ascii_lowercase());
    }
    let mut id = None;
    let mut classes = Vec::new();
    let mut attrs = Vec::new();
    while i < bytes.len() {
        match bytes[i] {
            b'#' => {
                i += 1;
                let start = i;
                while i < bytes.len() && is_ident(bytes[i]) {
                    i += 1;
                }
                id = Some(s[start..i].to_string());
            }
            b'.' => {
                i += 1;
                let start = i;
                while i < bytes.len() && is_ident(bytes[i]) {
                    i += 1;
                }
                classes.push(s[start..i].to_string());
            }
            b'[' => {
                i += 1;
                let name_start = i;
                while i < bytes.len() && bytes[i] != b'=' && bytes[i] != b']' {
                    i += 1;
                }
                let name = s[name_start..i].trim().to_ascii_lowercase();
                let mut value = String::new();
                if i < bytes.len() && bytes[i] == b'=' {
                    i += 1;
                    if i < bytes.len() && (bytes[i] == b'\'' || bytes[i] == b'"') {
                        let q = bytes[i];
                        i += 1;
                        let vstart = i;
                        while i < bytes.len() && bytes[i] != q {
                            i += 1;
                        }
                        value = s[vstart..i].to_string();
                        if i < bytes.len() {
                            i += 1;
                        }
                    } else {
                        let vstart = i;
                        while i < bytes.len() && bytes[i] != b']' {
                            i += 1;
                        }
                        value = s[vstart..i].to_string();
                    }
                }
                while i < bytes.len() && bytes[i] != b']' {
                    i += 1;
                }
                if i < bytes.len() {
                    i += 1;
                }
                attrs.push((name, value));
            }
            _ => i += 1,
        }
    }
    Compound {
        tag,
        id,
        classes,
        attrs,
    }
}

fn is_ws(b: u8) -> bool {
    matches!(b, b' ' | b'\t' | b'\n' | b'\r')
}

fn is_ident(b: u8) -> bool {
    b.is_ascii_alphanumeric() || b == b'-' || b == b'_' || b == b':'
}

fn is_attr_name(b: u8) -> bool {
    is_ident(b)
}

fn starts_ci(hay: &[u8], needle: &[u8]) -> bool {
    if hay.len() < needle.len() {
        return false;
    }
    hay[..needle.len()].eq_ignore_ascii_case(needle)
}

fn eq_ci(hay: &[u8], needle: &[u8]) -> bool {
    starts_ci(hay, needle)
}

fn find_ci_bytes(hay: &[u8], needle: &[u8]) -> Option<usize> {
    if needle.is_empty() || hay.len() < needle.len() {
        return None;
    }
    for i in 0..=hay.len() - needle.len() {
        if hay[i..i + needle.len()].eq_ignore_ascii_case(needle) {
            return Some(i);
        }
    }
    None
}

fn find_byte(hay: &[u8], b: u8) -> Option<usize> {
    hay.iter().position(|x| *x == b)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn descendant_and_attr() {
        let html = r#"<div class="cf-error-title"><span class="cf-code-label"><span>x</span></span></div>"#;
        assert!(html_has_selector(
            html,
            "div.cf-error-title span.cf-code-label span"
        ));
        let html = r#"<input name="cf-turnstile-response" value="">"#;
        assert!(html_has_selector(
            html,
            "input[name='cf-turnstile-response']"
        ));
    }
}
