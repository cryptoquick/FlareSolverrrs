//! Python `re.sub('HEADLESS', '', USER_AGENT, flags=re.IGNORECASE)` and window size.

pub const WINDOW_SIZE: (u32, u32) = (1920, 1080);

pub const WEBDRIVER_STEALTH_SCRIPT: &str =
    "Object.defineProperty(navigator, 'webdriver', {get: () => undefined});";

pub fn strip_headless_from_ua(ua: &str) -> String {
    let mut out = String::with_capacity(ua.len());
    let bytes = ua.as_bytes();
    let mut i = 0;
    let needle = b"headless";
    while i < bytes.len() {
        if i + needle.len() <= bytes.len()
            && bytes[i..i + needle.len()].eq_ignore_ascii_case(needle)
        {
            i += needle.len();
            continue;
        }
        out.push(bytes[i] as char);
        i += 1;
    }
    out
}
