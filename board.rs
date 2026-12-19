//! № 5. Номера клеток от 1 до 16 идут по строкам.
use crate::sat::{Clause, Cnf};
const CLUES: [(i32, usize); 9] = [
    (6, 3),
    (7, 1),
    (8, 1),
    (10, 1),
    (11, 0),
    (12, 0),
    (14, 1),
    (15, 0),
    (16, 0),
];
const ALL: u16 = (1 << CLUES.len()) - 1;

fn combinations(xs: &[i32], size: usize, sign: i32, prefix: &mut Clause, out: &mut Vec<Clause>) {
    if size == 0 {
        out.push(prefix.clone());
        return;
    }
    if size > xs.len() {
        return;
    }
    for i in 0..=xs.len() - size {
        prefix.push(sign * xs[i]);
        combinations(&xs[i + 1..], size - 1, sign, prefix, out);
        prefix.pop();
    }
}

fn exact(xs: &[i32], k: usize) -> Vec<Clause> {
    if k > xs.len() {
        return vec![vec![]];
    }
    let mut out = Vec::new();
    // В любых k+1 клетках есть пустая, в любых r-k+1 есть мина.
    combinations(xs, k + 1, -1, &mut vec![], &mut out);
    combinations(xs, xs.len() - k + 1, 1, &mut vec![], &mut out);
    out
}

fn board(changed: bool, mask: u16) -> Cnf {
    // Отключение подсказки не закрывает клетку.
    let mut clauses: Vec<_> = CLUES.iter().map(|&(i, _)| vec![-i]).collect();
    for (bit, (i, k)) in CLUES.into_iter().enumerate() {
        if mask & (1 << bit) == 0 {
            continue;
        }
        let neighbors: Vec<_> = (1..=16)
            .filter(|&j| {
                !CLUES.iter().any(|&(n, _)| n == j)
                    && ((i - 1) / 4 - (j - 1) / 4).abs() <= 1
                    && ((i - 1) % 4 - (j - 1) % 4).abs() <= 1
            })
            .collect();
        clauses.extend(exact(&neighbors, if changed && i == 10 { 0 } else { k }));
    }
    Cnf { vars: 16, clauses }
}

pub fn examples() -> [(&'static str, Cnf); 3] {
    let field = board(false, ALL);
    let mut unique = field.clone();
    let model = field.solve().expect("Для исходного поля есть решение");
    unique.clauses.push(model.iter().map(|x| -x).collect());
    [
        ("field", field),
        ("unique", unique),
        ("changed", board(true, ALL)),
    ]
}

pub fn conflicts() -> Vec<Vec<i32>> {
    let bad: Vec<_> = (0..=ALL)
        .map(|mask| board(true, mask).solve().is_none())
        .collect();
    let mut cores = Vec::new();
    for mask in 1..bad.len() {
        let bits: Vec<_> = (0..CLUES.len()).filter(|&b| mask & (1 << b) != 0).collect();
        // По монотонности достаточно проверить удаление по одной подсказке.
        if bad[mask] && bits.iter().all(|&b| !bad[mask ^ (1 << b)]) {
            cores.push(bits.iter().map(|&b| CLUES[b].0).collect::<Vec<_>>());
        }
    }
    cores.sort_by_key(Vec::len);
    cores
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn exact_for_all_small_assignments() {
        for n in 0..=6 {
            let xs: Vec<_> = (1..=n).collect();
            for k in 0..=n as usize + 1 {
                let cs = exact(&xs, k);
                for m in 0u32..1 << n {
                    let ok = cs.iter().all(|c| {
                        c.iter()
                            .any(|x| (m & (1 << (x.abs() - 1)) != 0) == (*x > 0))
                    });
                    assert_eq!(ok, m.count_ones() as usize == k);
                }
            }
        }
    }
    #[test]
    fn mines_and_minimal_conflicts() {
        let mines: Vec<_> = board(false, ALL)
            .solve()
            .unwrap()
            .into_iter()
            .filter(|&x| x > 0)
            .collect();
        assert_eq!(mines, [1, 3, 9]);
        assert_eq!(conflicts(), [vec![10, 14], vec![6, 7, 10]]);
    }
}
