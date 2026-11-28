//! Cookie-ul de sesiune: `HttpOnly`, ca scripturile din pagină să nu-l poată
//! citi, și `SameSite=Strict`, ca alt site să nu poată trimite cereri în numele
//! tău. Fără `Secure`: serverul merge pe HTTP, doar în rețeaua din casă.

use axum::http::HeaderMap;
use axum::http::header::COOKIE;

const NAME: &str = "noctura_session";

/// O lună; tot atât ține și sesiunea din `accounts.db` (vezi `sessions.rs`).
pub const MAX_AGE: u32 = 30 * 24 * 3600;

/// Cheia de sesiune din cererea browserului, dacă are una.
pub fn token(headers: &HeaderMap) -> Option<String> {
    for value in headers.get_all(COOKIE) {
        let Ok(text) = value.to_str() else {
            continue;
        };
        for pair in text.split(';') {
            if let Some((name, value)) = pair.trim().split_once('=')
                && name == NAME
            {
                return Some(value.to_string());
            }
        }
    }
    None
}

pub fn set(token: &str) -> String {
    format!("{NAME}={token}; Path=/; HttpOnly; SameSite=Strict; Max-Age={MAX_AGE}")
}

pub fn clear() -> String {
    format!("{NAME}=; Path=/; HttpOnly; SameSite=Strict; Max-Age=0")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_our_cookie_among_others() {
        let mut headers = HeaderMap::new();
        headers.insert(COOKIE, "a=1; noctura_session=abc; b=2".parse().unwrap());
        assert_eq!(token(&headers), Some("abc".to_string()));
        assert_eq!(token(&HeaderMap::new()), None);
    }
}
