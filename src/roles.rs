//! Rolurile fixe ale conturilor (PLAN.md, secțiunea 13): administratorul face tot,
//! editorul adaugă și schimbă filme, membrul doar se uită. Rolurile nu se fac de
//! mână, sunt doar acestea. Invitatul (fără cont, printr-un link) vine mai târziu.

use serde::Serialize;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Role {
    Administrator,
    Editor,
    Member,
}

impl Role {
    pub const ALL: [Role; 3] = [Role::Administrator, Role::Editor, Role::Member];

    /// Așa stă în `accounts.db` și așa se scrie în linia de comandă.
    pub fn as_str(self) -> &'static str {
        match self {
            Role::Administrator => "administrator",
            Role::Editor => "editor",
            Role::Member => "member",
        }
    }

    /// Primește și „admin”, mai ușor de scris în terminal.
    pub fn parse(text: &str) -> Option<Role> {
        match text.trim().to_lowercase().as_str() {
            "administrator" | "admin" => Some(Role::Administrator),
            "editor" => Some(Role::Editor),
            "member" => Some(Role::Member),
            _ => None,
        }
    }

    /// Poate adăuga, schimba și șterge filme și seriale.
    pub fn can_edit(self) -> bool {
        match self {
            Role::Administrator | Role::Editor => true,
            Role::Member => false,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roles_are_written_and_read_back() {
        for role in Role::ALL {
            assert_eq!(Role::parse(role.as_str()), Some(role));
        }
        assert_eq!(Role::parse(" Admin "), Some(Role::Administrator));
        assert_eq!(Role::parse("owner"), None);
        assert!(Role::Editor.can_edit() && !Role::Member.can_edit());
    }
}
