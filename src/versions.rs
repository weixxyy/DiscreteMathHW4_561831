//! Бонус B. В каждой группе выбирается максимум одна ревизия.
//! Подмножества записей книги перебираются только при поиске конфликта.
type Build<'a> = Vec<&'a str>;
enum Rule<'a> {
    Requires(&'a str, Vec<&'a str>),
    Excludes(&'a str, &'a str),
}
use Rule::{Excludes, Requires};

struct Book<'a> {
    groups: Vec<Vec<&'a str>>,
    entries: Vec<Vec<Rule<'a>>>,
}

impl Rule<'_> {
    fn holds(&self, build: &[&str]) -> bool {
        match self {
            Requires(source, options) => {
                !build.contains(source) || options.iter().any(|v| build.contains(v))
            }
            Excludes(a, b) => !(build.contains(a) && build.contains(b)),
        }
    }
}

fn example(lower: bool) -> Book<'static> {
    Book {
        groups: vec![
            vec!["s"],
            vec!["b1", "b2"],
            vec!["i1", "i2"],
            vec!["p1", "p2"],
            vec!["t"],
        ],
        entries: vec![
            vec![
                Requires("s", vec!["b1", "b2"]),
                Requires("s", vec!["i1", "i2"]),
            ],
            vec![
                Requires("b1", if lower { vec!["i1", "i2"] } else { vec!["i1"] }),
                Requires("b1", vec!["p2"]),
            ],
            vec![
                Requires("b2", vec!["i2"]),
                Requires("b2", if lower { vec!["p1", "p2"] } else { vec!["p1"] }),
            ],
            vec![Excludes("i2", "p2")],
            vec![Requires("t", vec!["b2"]), Requires("t", vec!["p2"])],
        ],
    }
}

/// Результат — все кратчайшие сборки либо минимальный по включению конфликт.
/// Номера записей в конфликте начинаются с 1.
fn resolve<'a>(
    book: &Book<'a>,
    required: &[&str],
    banned: &[&str],
) -> Result<Vec<Build<'a>>, Vec<usize>> {
    // Оставляем вариант без установки, а затем добавляем по одной ревизии.
    let mut pool = vec![vec![]];
    for group in &book.groups {
        let prefix_count = pool.len();
        for &v in group {
            if banned.contains(&v) {
                continue;
            }
            for i in 0..prefix_count {
                let mut candidate = pool[i].clone();
                candidate.push(v);
                pool.push(candidate);
            }
        }
    }
    pool.retain(|b| required.iter().all(|v| b.contains(v)));
    let matches = |b: &Build<'_>, ids: &[usize]| {
        ids.iter()
            .all(|&id| book.entries[id - 1].iter().all(|r| r.holds(b)))
    };
    let mut ids: Vec<_> = (1..=book.entries.len()).collect();
    let mut good: Vec<_> = pool.iter().filter(|b| matches(b, &ids)).cloned().collect();
    if let Some(min) = good.iter().map(Vec::len).min() {
        good.retain(|b| b.len() == min);
        good.sort();
        return Ok(good);
    }
    // Удаляем запись навсегда только если противоречие сохранилось.
    for i in (0..ids.len()).rev() {
        let id = ids.remove(i);
        if pool.iter().any(|b| matches(b, &ids)) {
            ids.insert(i, id);
        }
    }
    Err(ids)
}

pub fn demo() {
    for lower in [false, true] {
        let book = example(lower);
        println!(
            "Режим «{}»",
            if lower {
                "не ниже"
            } else {
                "точная версия"
            }
        );
        for (label, r, b) in [
            ("s", vec!["s"], vec![]),
            ("s + t", vec!["s", "t"], vec![]),
            ("s без i1", vec!["s"], vec!["i1"]),
        ] {
            match resolve(&book, &r, &b) {
                Ok(good) => {
                    let names = good.iter().map(|b| b.join(" ")).collect::<Vec<_>>();
                    println!("  {label} → {}", names.join(" | "));
                }
                Err(core) => println!("  {label} → UNSAT, конфликт записей {core:?}"),
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn all_shortest_builds() {
        for lower in [false, true] {
            let book = example(lower);
            let one = vec!["s", "b1", "i1", "p2"];
            let two = vec!["s", "b2", "i2", "p1"];
            assert_eq!(resolve(&book, &["s"], &[]), Ok(vec![one, two.clone()]));
            assert_eq!(resolve(&book, &["s"], &["i1"]), Ok(vec![two]));
        }
    }
    #[test]
    fn conflict_depends_on_version_semantics() {
        for (lower, ids) in [(false, vec![3, 5]), (true, vec![3, 4, 5])] {
            let required = ["s", "t"];
            assert_eq!(resolve(&example(lower), &required, &[]), Err(ids.clone()));
            for id in ids {
                let mut reduced = example(lower);
                reduced.entries.remove(id - 1);
                assert!(resolve(&reduced, &required, &[]).is_ok());
            }
        }
    }
    #[test]
    fn another_book() {
        let book = Book {
            groups: vec![vec!["editor"], vec!["lib1", "lib2", "lib3"]],
            entries: vec![vec![Requires("editor", vec!["lib2", "lib3"])]],
        };
        assert_eq!(
            resolve(&book, &["editor"], &["lib2"]),
            Ok(vec![vec!["editor", "lib3"]])
        );
        assert_eq!(resolve(&book, &["editor"], &["lib2", "lib3"]), Err(vec![1]));
    }
}
