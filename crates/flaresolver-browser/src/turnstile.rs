//! Turnstile is `tabs_till_verify` only: Tab `n` times, then Space.
//! `CAPTCHA_SOLVER` is not implemented.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CdpKey {
    Tab,
    Space,
}

impl CdpKey {
    pub fn key_name(self) -> &'static str {
        match self {
            CdpKey::Tab => "Tab",
            CdpKey::Space => " ",
        }
    }

    pub fn code(self) -> &'static str {
        match self {
            CdpKey::Tab => "Tab",
            CdpKey::Space => "Space",
        }
    }

    pub fn windows_virtual_key_code(self) -> i32 {
        match self {
            CdpKey::Tab => 9,
            CdpKey::Space => 32,
        }
    }
}

pub fn turnstile_key_sequence(tabs: u32) -> Vec<CdpKey> {
    let mut keys = Vec::with_capacity(tabs as usize + 1);
    for _ in 0..tabs {
        keys.push(CdpKey::Tab);
    }
    keys.push(CdpKey::Space);
    keys
}

pub fn captcha_solver_is_implemented() -> bool {
    false
}
