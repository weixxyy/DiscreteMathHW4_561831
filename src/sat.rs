//! Учебный DPLL для небольших КНФ. Литерал ±i задаёт знак переменной i.
pub type Clause = Vec<i32>;
pub type Model = Vec<i32>;

#[derive(Debug, PartialEq, Clone)]
pub struct Cnf {
    pub vars: usize,
    pub clauses: Vec<Clause>,
}

impl Cnf {
    pub fn parse(text: &str) -> Result<Self, String> {
        let mut lines = text
            .lines()
            .map(str::trim)
            .filter(|s| !s.is_empty() && !s.starts_with('c'));
        let header = lines
            .next()
            .ok_or("Нет заголовка")?
            .split_whitespace()
            .collect::<Vec<_>>();
        let ["p", "cnf", n, m] = header.as_slice() else {
            return Err("Ожидался заголовок p cnf N M".into());
        };
        let vars: usize = n.parse().map_err(|_| "Неверное число переменных")?;
        if vars > 64 {
            return Err("Учебный решатель поддерживает до 64 переменных".into());
        }
        let count: usize = m.parse().map_err(|_| "Неверное число дизъюнктов")?;
        let mut clauses = Vec::new();
        let mut row = Vec::new();
        for token in lines.flat_map(str::split_whitespace) {
            let lit: i32 = token
                .parse()
                .map_err(|_| format!("Неизвестный литерал {token}"))?;
            if lit.unsigned_abs() as usize > vars {
                return Err(format!("Литерал {lit} вне диапазона"));
            }
            if lit == 0 {
                clauses.push(std::mem::take(&mut row))
            } else {
                row.push(lit)
            }
        }
        if !row.is_empty() {
            return Err("После последнего дизъюнкта нужен 0".into());
        }
        if count != clauses.len() {
            return Err("Число дизъюнктов не совпало с заголовком".into());
        }
        Ok(Self { vars, clauses })
    }

    pub fn dimacs(&self) -> String {
        let mut s = format!("p cnf {} {}\n", self.vars, self.clauses.len());
        for clause in &self.clauses {
            for lit in clause {
                s.push_str(&format!("{lit} "));
            }
            s.push_str("0\n");
        }
        s
    }

    pub fn solve(&self) -> Option<Model> {
        // Сохраняем исходную запись DIMACS. Повторы убираем только в рабочей копии.
        let mut clauses = self.clauses.clone();
        for row in &mut clauses {
            row.sort_unstable();
            row.dedup();
        }
        let model = search(clauses, (1..=self.vars as i32).map(|i| -i).collect())?;
        debug_assert!(self
            .clauses
            .iter()
            .all(|c| c.iter().any(|l| model.contains(l))));
        Some(model)
    }
}

fn assign(clauses: &mut Vec<Clause>, model: &mut [i32], lit: i32) {
    model[lit.unsigned_abs() as usize - 1] = lit;
    clauses.retain(|c| !c.contains(&lit));
    for row in clauses {
        row.retain(|&x| x != -lit);
    }
}

fn search(mut clauses: Vec<Clause>, mut model: Model) -> Option<Model> {
    loop {
        if clauses.is_empty() {
            return Some(model);
        }
        if clauses.iter().any(Vec::is_empty) {
            return None;
        }
        if let Some(unit) = clauses.iter().find(|c| c.len() == 1).map(|c| c[0]) {
            assign(&mut clauses, &mut model, unit);
            continue;
        }
        // Сначала пробуем 0. При конфликте откатываемся и ставим 1.
        let v = clauses.iter().flatten().map(|lit| lit.abs()).min()?;
        let (mut left, mut trial) = (clauses.clone(), model.clone());
        assign(&mut left, &mut trial, -v);
        if let Some(answer) = search(left, trial) {
            return Some(answer);
        }
        assign(&mut clauses, &mut model, v);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn empty_formula_and_empty_clause() {
        assert_eq!(Cnf::parse("p cnf 0 0").unwrap().solve(), Some(vec![]));
        assert_eq!(Cnf::parse("p cnf 0 1\n0").unwrap().solve(), None);
    }
    #[test]
    fn backtrack_and_parse_comments() {
        let f = Cnf::parse("c test\np cnf 2 2\n1 2\n0 1 -2 0").unwrap();
        assert_eq!(f.solve().unwrap()[0], 1);
        assert_eq!(Cnf::parse(&f.dimacs()).unwrap(), f);
    }
    #[test]
    fn reject_invalid_dimacs() {
        for file in [
            "",
            "p cnf 1 1\n1",
            "p cnf 1 1\n2 0",
            "p cnf 1 0\n1 0",
            "p cnf 65 0",
            "p cnf 1 1\n-2147483648 0",
        ] {
            assert!(Cnf::parse(file).is_err());
        }
    }
}
