//! Ce titluri ale serverului vede un cont, verificat la fiecare cerere (listă,
//! redare, subtitrări, add-on): administratorul vede tot; ceilalți, titlurile
//! fără bibliotecă și pe cele din bibliotecile primite. Cu limită de vârstă, doar
//! titlurile încadrate până la ea: unul neîncadrat nu e sigur pentru un copil.
//! Fără cont (add-on public) se văd doar titlurile fără bibliotecă.

use std::collections::HashMap;

use crate::accounts::{Account, Accounts};
use crate::roles::Role;
use crate::title_rules::{Rule, top_folder};

pub struct Sight {
    /// `None` = toate bibliotecile (administratorul).
    libraries: Option<Vec<i64>>,
    max_age: Option<u8>,
    rules: HashMap<String, Rule>,
}

impl Sight {
    pub fn of(accounts: &Accounts, account: Option<&Account>) -> anyhow::Result<Sight> {
        let rules = accounts.title_rules()?;
        let Some(account) = account else {
            return Ok(Sight {
                libraries: Some(Vec::new()),
                max_age: None,
                rules,
            });
        };
        if account.role == Role::Administrator {
            return Ok(Sight {
                libraries: None,
                max_age: None,
                rules,
            });
        }
        let libraries = Some(accounts.account_libraries(account.id)?);
        let max_age = accounts.limits(account.id)?.max_age;
        Ok(Sight {
            libraries,
            max_age,
            rules,
        })
    }

    pub fn sees(&self, path: &str) -> bool {
        let Some(libraries) = &self.libraries else {
            return true;
        };
        let rule = self
            .rules
            .get(top_folder(path))
            .copied()
            .unwrap_or_default();
        if let Some(library) = rule.library
            && !libraries.contains(&library)
        {
            return false;
        }
        match (self.max_age, rule.age) {
            (None, _) => true,
            (Some(max), Some(age)) => age <= max,
            (Some(_), None) => false,
        }
    }
}
