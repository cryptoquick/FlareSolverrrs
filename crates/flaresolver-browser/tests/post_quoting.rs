//! POST data-URL quoting must match src/flaresolverr_service.py `_post_request`.

use flaresolver_browser::{build_post_data_url, build_post_form, build_post_html};

#[test]
fn simple_pairs() {
    let form = build_post_form("https://example.com/x", "a=b&c=d");
    assert!(
        form.starts_with(r#"<form id="hackForm" action="https://example.com/x" method="POST">"#)
    );
    assert!(form.contains(r#"<input type="text" name="a" value="b"><br>"#));
    assert!(form.contains(r#"<input type="text" name="c" value="d"><br>"#));
    assert!(form.ends_with("</form>"));
}

#[test]
fn leading_question_mark_stripped() {
    let form = build_post_form("https://example.com/x", "?a=b");
    assert!(form.contains(r#"name="a" value="b""#));
    assert!(!form.contains("name=\"?a\""));
}

#[test]
fn submit_field_skipped_after_unquote() {
    let form = build_post_form("https://example.com/x", "submit=1&a=b");
    assert!(!form.contains("name=\"submit\""));
    assert!(form.contains(r#"name="a" value="b""#));
}

#[test]
fn quoted_quote_then_percent_then_html_escape() {
    // Python: value.replace('"','&quot;'); then escape(quote(value))
    // hello"world -> hello&quot;world -> hello%26quot%3Bworld
    let form = build_post_form("https://example.com/x", r#"a=hello"world"#);
    assert!(
        form.contains(r#"value="hello%26quot%3Bworld""#),
        "got {form}"
    );
}

#[test]
fn spaces_and_ampersand_in_values() {
    let form = build_post_form("https://example.com/x", "na+me=val ue");
    // unquote does not treat + as space; quote encodes space as %20
    assert!(form.contains("name=\"na%2Bme\""), "got {form}");
    assert!(form.contains("value=\"val%20ue\""), "got {form}");
}

#[test]
fn already_percent_encoded_is_unquoted_then_quoted() {
    let form = build_post_form("https://example.com/x", "a=b%20c");
    assert!(form.contains(r#"value="b%20c""#), "got {form}");
}

#[test]
fn pair_without_equals_has_empty_value() {
    let form = build_post_form("https://example.com/x", "onlyname");
    assert!(form.contains(r#"name="onlyname" value="""#), "got {form}");
}

#[test]
fn empty_post_data_still_emits_one_empty_pair() {
    // ''.split('&') == ['']; Python still emits an empty input
    let form = build_post_form("https://example.com/x", "");
    assert!(
        form.contains(r#"<input type="text" name="" value=""><br>"#),
        "got {form}"
    );
}

#[test]
fn html_and_url_special_chars() {
    // Python `_post_request` splits on '&' before unquote / escape(quote(...)).
    // "a=<&'>" -> ["a=<", "'>"]; quote then html.escape (quote=True).
    let form = build_post_form("https://example.com/x", "a=<&'>");
    assert!(
        form.contains(r#"<input type="text" name="a" value="%3C"><br>"#),
        "got {form}"
    );
    assert!(
        form.contains(r#"<input type="text" name="%27%3E" value=""><br>"#),
        "got {form}"
    );

    // %26 is not a splitter; unquote makes value <&'>, then quote -> %3C%26%27%3E.
    let form = build_post_form("https://example.com/x", "a=<%26'>");
    assert!(form.contains("value=\"%3C%26%27%3E\""), "got {form}");
}

#[test]
fn slash_in_name_is_not_quoted() {
    let form = build_post_form("https://example.com/x", "a/b=c");
    assert!(form.contains(r#"name="a/b""#), "got {form}");
}

#[test]
fn data_url_and_html_wrapper_match_python() {
    let html = build_post_html("https://example.com/x", "a=b");
    assert!(html.starts_with('\n'));
    assert!(html.contains("<!DOCTYPE html>"));
    assert!(html.contains(r#"document.getElementById('hackForm').submit();"#));
    let url = build_post_data_url("https://example.com/x", "a=b");
    assert!(url.starts_with("data:text/html;charset=utf-8,"));
    assert!(url.contains(&html));
    assert!(!url[url.find(',').unwrap() + 1..].starts_with("%"));
}
