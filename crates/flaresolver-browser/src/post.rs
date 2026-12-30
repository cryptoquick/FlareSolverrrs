//! Port of `_post_request` quoting: unquote, skip `submit`, `"` -> `&quot;`,
//! then `html.escape(urllib.parse.quote(...))`, data URL not percent-encoded.

pub fn build_post_form(url: &str, post_data: &str) -> String {
    let mut post_form = format!(r#"<form id="hackForm" action="{url}" method="POST">"#);
    let query_string = post_data.strip_prefix('?').unwrap_or(post_data);
    for pair in query_string.split('&') {
        let mut parts = pair.splitn(2, '=');
        let raw_name = parts.next().unwrap_or("");
        let raw_value = parts.next().unwrap_or("");
        let name = python_unquote(raw_name);
        if name == "submit" {
            continue;
        }
        let mut value = python_unquote(raw_value);
        value = value.replace('"', "&quot;");
        post_form.push_str(&format!(
            r#"<input type="text" name="{}" value="{}"><br>"#,
            html_escape(&python_quote(&name)),
            html_escape(&python_quote(&value))
        ));
    }
    post_form.push_str("</form>");
    post_form
}

pub fn build_post_html(url: &str, post_data: &str) -> String {
    let post_form = build_post_form(url, post_data);
    format!(
        "\n        <!DOCTYPE html>\n        <html>\n        <body>\n            {post_form}\n            <script>document.getElementById('hackForm').submit();</script>\n        </body>\n        </html>"
    )
}

pub fn build_post_data_url(url: &str, post_data: &str) -> String {
    let html_content = build_post_html(url, post_data);
    format!("data:text/html;charset=utf-8,{html_content}")
}

fn python_unquote(s: &str) -> String {
    let bytes = s.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' && i + 2 < bytes.len() {
            if let (Some(h), Some(l)) = (from_hex(bytes[i + 1]), from_hex(bytes[i + 2])) {
                out.push((h << 4) | l);
                i += 3;
                continue;
            }
        }
        out.push(bytes[i]);
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

fn python_quote(s: &str) -> String {
    let mut out = String::new();
    for &b in s.as_bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'.' | b'_' | b'~' | b'/' => {
                out.push(b as char);
            }
            _ => out.push_str(&format!("%{b:02X}")),
        }
    }
    out
}

fn html_escape(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#x27;")
}

fn from_hex(b: u8) -> Option<u8> {
    match b {
        b'0'..=b'9' => Some(b - b'0'),
        b'a'..=b'f' => Some(b - b'a' + 10),
        b'A'..=b'F' => Some(b - b'A' + 10),
        _ => None,
    }
}
