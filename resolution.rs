//! № 6. Номера родителей начинаются с 1, как в бумажном выводе.
use std::collections::BTreeSet;
type Step = (usize, usize, i32, &'static [i32]);
type Row = BTreeSet<i32>;

const LOG: &[&[i32]] = &[&[1, 2], &[-1, 3], &[-2, 3], &[-3]];
const PROOF: &[Step] = &[(1, 2, 1, &[2, 3]), (5, 3, 2, &[3]), (6, 4, 3, &[])];
const NO_UNITS: &[&[i32]] = &[&[1, 2], &[1, -2], &[-1, 2], &[-1, -2]];
const PAIRS: &[Step] = &[(1, 2, 2, &[1]), (3, 4, 2, &[-1]), (5, 6, 1, &[])];
const PIGEONS: &[&[i32]] = &[
    &[1, 2],
    &[3, 4],
    &[5, 6],
    &[-1, -3],
    &[-1, -5],
    &[-3, -5],
    &[-2, -4],
    &[-2, -6],
    &[-4, -6],
    &[-1, -2],
    &[-3, -4],
    &[-5, -6],
];
const HOLES: &[Step] = &[
    (2, 4, 3, &[-1, 4]),
    (3, 5, 5, &[-1, 6]),
    (13, 9, 4, &[-1, -6]),
    (14, 15, 6, &[-1]),
    (2, 7, 4, &[-2, 3]),
    (3, 8, 6, &[-2, 5]),
    (17, 6, 3, &[-2, -5]),
    (18, 19, 5, &[-2]),
    (1, 16, 1, &[2]),
    (21, 20, 2, &[]),
];

fn check(cnf: &[&[i32]], steps: &[Step]) -> Result<(), String> {
    let mut db: Vec<Row> = cnf.iter().map(|r| r.iter().copied().collect()).collect();
    for &(i, j, p, claim) in steps {
        let n = db.len() + 1;
        let parent = |k: usize| {
            k.checked_sub(1)
                .and_then(|index| db.get(index))
                .ok_or_else(|| format!("Шаг {n}. Нет строки {k}"))
        };
        let (left, right) = (parent(i)?, parent(j)?);
        if p <= 0 || !left.contains(&p) || !right.contains(&-p) {
            return Err(format!("Шаг {n}. Нет пары по переменной {p}"));
        }
        // Удаляем по одному литералу именно из его родительской строки.
        let result: Row = left
            .iter()
            .copied()
            .filter(|&x| x != p)
            .chain(right.iter().copied().filter(|&x| x != -p))
            .collect();
        if result != claim.iter().copied().collect() {
            return Err(format!("Шаг {n}. Ожидалось {result:?}, заявлено {claim:?}"));
        }
        db.push(result);
    }
    if db.last().is_some_and(Row::is_empty) {
        Ok(())
    } else {
        Err("В конце нужна пустая скобка".into())
    }
}

pub fn demo() -> Result<(), String> {
    for (title, cnf, steps) in [
        ("Журнал", LOG, PROOF),
        ("Без единичных скобок", NO_UNITS, PAIRS),
        ("Голуби", PIGEONS, HOLES),
    ] {
        check(cnf, steps)?;
        println!(
            "{title}. Шаги {}–{} проверены, выведена пустая скобка.",
            cnf.len() + 1,
            cnf.len() + steps.len()
        );
    }
    let error = check(LOG, &[(1, 2, 1, &[3])]).expect_err("Потерян литерал B");
    println!("Контрольная ошибка обнаружена. {error}");
    Ok(())
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn valid_derivations() {
        check(LOG, PROOF).unwrap();
        check(NO_UNITS, PAIRS).unwrap();
        check(PIGEONS, HOLES).unwrap();
    }
    #[test]
    fn invalid_derivations() {
        for step in [
            (1, 2, 1, &[3][..]),
            (0, 2, 1, &[]),
            (1, 5, 1, &[]),
            (1, 2, 0, &[]),
        ] {
            assert!(check(LOG, &[step]).unwrap_err().starts_with("Шаг 5"));
        }
        assert!(check(LOG, &PROOF[..2]).is_err());
        assert!(check(&[&[1, 2], &[-1, -2]], &[(1, 2, 1, &[])]).is_err());
    }
}
