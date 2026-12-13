use crate::domain::random::Rng;

pub const LAKES: &[&str] = &[
    "Lagoa Serena",
    "Lagoa das Garças",
    "Lagoa Azul",
    "Lagoa do Sossego",
    "Lagoa Espelho",
    "Lagoa dos Patos",
    "Lagoa Dourada",
    "Lagoa da Paz",
    "Lagoa Mansa",
    "Lagoa do Céu",
];

pub const WATERFALLS: &[&str] = &[
    "Cachoeira do Véu",
    "Cachoeira Cantante",
    "Cachoeira da Bênção",
    "Cachoeira das Andorinhas",
    "Cachoeira Cristalina",
];

pub const BEACHES: &[&str] = &[
    "Praia das Conchas",
    "Praia do Horizonte",
    "Praia Mansa",
    "Praia dos Golfinhos",
    "Praia do Sol Nascente",
    "Praia da Brisa",
];

pub const SHRINES: &[&str] = &[
    "Oratório da Estrada",
    "Oratório das Flores",
    "Oratório do Caminho",
    "Oratório da Ponte",
    "Oratório do Pôr do Sol",
    "Oratório da Esperança",
    "Oratório do Viajante",
    "Oratório das Andorinhas",
];

pub struct NameBook {
    rng: Rng,
    given: Vec<String>,
}

impl NameBook {
    pub fn new(seed: u64) -> NameBook {
        NameBook {
            rng: Rng::new(seed),
            given: Vec::new(),
        }
    }

    pub fn take(&mut self, pool: &[&str]) -> String {
        let fresh: Vec<&str> = pool
            .iter()
            .copied()
            .filter(|name| !self.was_given(name))
            .collect();
        let name = if fresh.is_empty() {
            self.numbered(pool)
        } else {
            (*self.rng.pick(&fresh)).to_owned()
        };
        self.given.push(name.clone());
        name
    }

    fn numbered(&mut self, pool: &[&str]) -> String {
        let base = *self.rng.pick(pool);
        let mut number = 2;
        while self.was_given(&format!("{base} {number}")) {
            number += 1;
        }
        format!("{base} {number}")
    }

    fn was_given(&self, name: &str) -> bool {
        self.given.iter().any(|given| given == name)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_never_repeat_even_after_the_pool_runs_out() {
        let mut book = NameBook::new(9);
        let names: Vec<String> = (0..12)
            .map(|_| book.take(&["Lagoa Azul", "Lagoa Mansa"]))
            .collect();
        let mut unique = names.clone();
        unique.sort();
        unique.dedup();
        assert_eq!(unique.len(), names.len());
    }
}
