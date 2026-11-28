//! Ce nume și ce parole primește un cont nou. Mesajele sunt în română; aplicația
//! le traduce cu `tr()`, iar serverul fără interfață le scrie așa în terminal.

/// De ce nu s-a putut face contul.
#[derive(Debug, PartialEq)]
pub enum Refused {
    EmptyName,
    LongName,
    BadName,
    ShortPassword,
    Taken,
}

/// Parola cea mai scurtă pe care o primim; în casă ajunge, cu argon2 și întârzierea
/// de la o parolă greșită (vezi `login.rs`).
pub const MIN_PASSWORD: usize = 8;

impl Refused {
    pub fn message(&self) -> &'static str {
        match self {
            Refused::EmptyName => "Scrie un nume pentru cont.",
            Refused::LongName => "Numele e prea lung (cel mult 32 de caractere).",
            Refused::BadName => "Numele poate avea doar litere, cifre, spații, „-” și „_”.",
            Refused::ShortPassword => "Parola trebuie să aibă cel puțin 8 caractere.",
            Refused::Taken => "Există deja un cont cu acest nume.",
        }
    }
}

impl Refused {
    /// Pentru pagina web, care are textele ei în `words.js`.
    pub fn code(&self) -> &'static str {
        match self {
            Refused::EmptyName => "empty-name",
            Refused::LongName => "long-name",
            Refused::BadName => "bad-name",
            Refused::ShortPassword => "short-password",
            Refused::Taken => "taken",
        }
    }
}

impl std::fmt::Display for Refused {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.write_str(self.message())
    }
}

/// Ca `anyhow` să-l poată purta; aplicația îl găsește înapoi cu `downcast_ref`.
impl std::error::Error for Refused {}

pub fn check(name: &str, password: &str) -> Result<(), Refused> {
    if name.is_empty() {
        return Err(Refused::EmptyName);
    }
    if name.chars().count() > 32 {
        return Err(Refused::LongName);
    }
    for letter in name.chars() {
        let allowed = letter.is_alphanumeric() || letter == ' ' || letter == '-' || letter == '_';
        if !allowed {
            return Err(Refused::BadName);
        }
    }
    if password.chars().count() < MIN_PASSWORD {
        return Err(Refused::ShortPassword);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_and_passwords_are_checked() {
        assert_eq!(check("Ana", "12345678"), Ok(()));
        assert_eq!(check("Ștefan-2", "12345678"), Ok(()));
        assert_eq!(check("", "12345678"), Err(Refused::EmptyName));
        assert_eq!(check("a<b>", "12345678"), Err(Refused::BadName));
        assert_eq!(check("Ana", "scurtă"), Err(Refused::ShortPassword));
        assert_eq!(check(&"a".repeat(33), "12345678"), Err(Refused::LongName));
    }
}
