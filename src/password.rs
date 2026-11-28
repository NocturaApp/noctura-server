//! Parolele conturilor: se păstrează doar hash-ul argon2 (cu sare aleatoare,
//! în formatul PHC, de exemplu `$argon2id$v=19$...`), niciodată parola în clar.
//! Tot de aici vin și cheile de sesiune, din același generator al sistemului.

use argon2::password_hash::rand_core::{OsRng, RngCore};
use argon2::password_hash::{PasswordHash, SaltString};
use argon2::{Argon2, PasswordHasher, PasswordVerifier};

/// Hash-ul de păstrat pentru `password`.
pub fn hash(password: &str) -> anyhow::Result<String> {
    let salt = SaltString::generate(&mut OsRng);
    let hashed = Argon2::default()
        .hash_password(password.as_bytes(), &salt)
        .map_err(|error| anyhow::anyhow!("nu pot face hash-ul parolei: {error}"))?;
    Ok(hashed.to_string())
}

/// Parola se potrivește cu hash-ul păstrat. Un hash stricat nu se potrivește cu nimic.
pub fn verify(password: &str, stored: &str) -> bool {
    let Ok(parsed) = PasswordHash::new(stored) else {
        return false;
    };
    Argon2::default()
        .verify_password(password.as_bytes(), &parsed)
        .is_ok()
}

/// O cheie de sesiune: 32 de octeți aleatori, scriși în hex.
pub fn new_token() -> String {
    let mut bytes = [0u8; 32];
    OsRng.fill_bytes(&mut bytes);
    let mut token = String::new();
    for byte in bytes {
        token.push_str(&format!("{byte:02x}"));
    }
    token
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_right_password_matches() {
        let stored = hash("parola-buna").unwrap();
        assert!(stored.starts_with("$argon2"));
        assert!(!stored.contains("parola-buna"));
        assert!(verify("parola-buna", &stored));
        assert!(!verify("parola-rea", &stored));
        assert!(!verify("parola-buna", "nu e un hash"));
    }

    #[test]
    fn tokens_are_long_and_different() {
        let first = new_token();
        assert_eq!(first.len(), 64);
        assert_ne!(first, new_token());
    }
}
