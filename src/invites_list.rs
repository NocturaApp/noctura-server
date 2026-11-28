//! Invitațiile încă bune, pentru pagina „Conturi”, și retragerea uneia. Cele
//! expirate se șterg când se cere lista, ca tabelul să nu crească degeaba.

use rusqlite::params;

use crate::account_roles::role_of;
use crate::accounts::Accounts;
use crate::invites::Invite;

impl Accounts {
    pub fn invites(&self) -> anyhow::Result<Vec<Invite>> {
        self.conn.execute(
            "DELETE FROM invites WHERE expires_at <= unixepoch()",
            params![],
        )?;
        let sql = "SELECT id, role, made_by, datetime(expires_at, 'unixepoch', 'localtime')
                   FROM invites ORDER BY id";
        let mut statement = self.conn.prepare(sql)?;
        let rows = statement.query_map(params![], |row| {
            Ok(Invite {
                id: row.get(0)?,
                role: role_of(&row.get::<_, String>(1)?),
                made_by: row.get(2)?,
                expires: row.get(3)?,
            })
        })?;
        let mut list = Vec::new();
        for row in rows {
            list.push(row?);
        }
        Ok(list)
    }

    /// `true` dacă invitația exista.
    pub fn remove_invite(&self, id: i64) -> anyhow::Result<bool> {
        let sql = "DELETE FROM invites WHERE id = ?1";
        Ok(self.conn.execute(sql, params![id])? > 0)
    }
}

#[cfg(test)]
mod tests {
    use crate::accounts::Accounts;
    use crate::roles::Role;

    #[test]
    fn an_invite_works_once_with_its_role() {
        let accounts = Accounts::open_in_memory().unwrap();
        accounts.add("Ana", "parola-ana").unwrap();
        let code = accounts.new_invite(Role::Editor, "Ana").unwrap();
        assert_eq!(accounts.invite_role(&code).unwrap(), Some(Role::Editor));
        assert_eq!(accounts.invites().unwrap().len(), 1);
        // Un nume luat nu consumă invitația.
        assert!(accounts.use_invite(&code, "ana", "parola-noua").is_err());
        let eva = accounts
            .use_invite(&code, "Eva", "parola-eva")
            .unwrap()
            .unwrap();
        assert_eq!(eva.role, Role::Editor);
        assert!(
            accounts
                .use_invite(&code, "Ion", "parola-ion")
                .unwrap()
                .is_none()
        );
        assert!(accounts.invite_role("altceva").unwrap().is_none());

        let other = accounts.new_invite(Role::Member, "Ana").unwrap();
        let id = accounts.invites().unwrap()[0].id;
        assert!(accounts.remove_invite(id).unwrap());
        assert!(accounts.invite_role(&other).unwrap().is_none());
    }
}
