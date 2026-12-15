use std::collections::HashMap;

use crate::error::{PlustResult, RuntimeError};

use super::value::Value;

// Scopes de l'appelant mis de côté par `enter_function`, à rendre à `exit_function`.
// Champ privé : impossible de les modifier ou d'en fabriquer entre les deux.
pub struct SavedScopes(Vec<HashMap<String, Value>>);

// Pile de scopes : scopes[0] = global, le dernier = bloc en cours.
// Une pile suffit : un bloc ouvre un scope, on empile, on dépile en sortant.
pub struct Environment {
    scopes: Vec<HashMap<String, Value>>,
}

impl Environment {
    pub fn new() -> Self {
        Self {
            scopes: vec![HashMap::new()],
        }
    }

    pub fn push_scope(&mut self) {
        self.scopes.push(HashMap::new());
    }

    pub fn pop_scope(&mut self) {
        // ne jamais retirer le scope global
        if self.scopes.len() > 1 {
            self.scopes.pop();
        }
    }

    pub fn enter_function(&mut self) -> SavedScopes {
        // Une fonction ne voit que le scope global (ONE_PAGER : seules les variables
        // déclarées dans `setup` sont partagées avec les fonctions) : on met de côté
        // tous les scopes de l'appelant sauf scopes[0], qu'on restaurera à la sortie.
        let saved_scopes = self.scopes.split_off(1);
        self.push_scope();
        SavedScopes(saved_scopes)
    }

    pub fn exit_function(&mut self, saved_scopes: SavedScopes) {
        self.scopes.truncate(1);
        self.scopes.extend(saved_scopes.0);
    }

    pub fn define(&mut self, name: String, value: Value) {
        if let Some(table) = self.scopes.last_mut() {
            table.insert(name, value);
        }
    }

    // Variables du scope global (scopes[0]), triées : l'auto-complétion du REPL s'en sert.
    // On n'expose pas les scopes locaux, ils appartiennent à l'appel en cours.
    pub fn global_names(&self) -> Vec<String> {
        let mut names: Vec<String> = self.scopes[0].keys().cloned().collect();
        names.sort();
        names
    }

    pub fn contains(&self, name: &str) -> bool {
        self.scopes.iter().any(|scope| scope.contains_key(name))
    }

    pub fn get(&self, name: &str, line: usize, column: usize) -> PlustResult<Value> {
        // du bloc en cours vers le global : la variable la plus proche gagne
        for scope in self.scopes.iter().rev() {
            if let Some(value) = scope.get(name) {
                return Ok(value.clone());
            }
        }
        Err(RuntimeError::new(
            format!("Unknown variable '{}'", name),
            line,
            column,
        ))
    }

    pub fn assign(
        &mut self,
        name: &str,
        value: Value,
        line: usize,
        column: usize,
    ) -> PlustResult<()> {
        // Comme get : on cherche du bloc le plus proche vers le global.
        for scope in self.scopes.iter_mut().rev() {
            if let Some(slot) = scope.get_mut(name) {
                // slot pointe vers la case : *slot = remplace son contenu
                *slot = value;
                return Ok(());
            }
        }
        Err(RuntimeError::new(
            format!("Undefined variable '{}'", name),
            line,
            column,
        ))
    }
}
