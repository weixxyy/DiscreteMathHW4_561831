//! № 1–4. Биты входа читаются слева направо, начиная со старшего.
use std::collections::HashMap;

fn majority(n: u32) -> bool {
    n.count_ones() >= 2
}
fn nand(a: bool, b: bool) -> bool {
    !(a && b)
}
fn table(f: impl Fn(u32) -> bool) -> String {
    (0..8).map(|i| if f(i) { '1' } else { '0' }).collect()
}
fn bits(i: u32) -> (bool, bool, bool) {
    (i & 4 != 0, i & 2 != 0, i & 1 != 0)
}
fn polynomial(i: u32) -> bool {
    let (x, y, z) = bits(i);
    (x & y) ^ (x & z) ^ (y & z)
}
fn gates(i: u32) -> bool {
    let (x, y, z) = bits(i);
    let u = nand(x, y);
    let t = nand(nand(x, u), nand(y, u));
    nand(u, nand(z, t))
}
fn dnf(i: u32) -> (bool, bool) {
    let (a, b, c, d) = (i & 8 != 0, i & 4 != 0, i & 2 != 0, i & 1 != 0);
    (!b || c || (!a && d), (!a && c == d) || (!b && c != d))
}

/// Вершины 0 и 1 — терминалы. В таблицу заносим только разные тройки.
fn size(order: &[usize], f: impl Fn(u32) -> bool) -> usize {
    fn build(
        vars: &[usize],
        word: u32,
        nodes: &mut HashMap<(usize, usize, usize), usize>,
        f: &impl Fn(u32) -> bool,
    ) -> usize {
        let Some((&v, tail)) = vars.split_first() else {
            return usize::from(f(word));
        };
        let low = build(tail, word, nodes, f);
        let high = build(tail, word | (1 << v), nodes, f);
        if low == high {
            return low;
        }
        let next = nodes.len() + 2;
        *nodes.entry((v, low, high)).or_insert(next)
    }
    let mut nodes = HashMap::new();
    build(order, 0, &mut nodes, &f);
    nodes.len()
}
fn mux(i: u32) -> bool {
    let (x, y, z) = bits(i);
    if x {
        y
    } else {
        z
    }
}
fn counts() -> [usize; 4] {
    let order = [2, 1, 0];
    [
        size(&order, majority),
        size(&order, mux),
        size(&[1, 0, 2], mux),
        size(&order, |m| m.count_ones() % 2 == 1),
    ]
}
fn pairs(n: usize) -> (usize, usize) {
    let paired: Vec<_> = (0..n).flat_map(|i| [i, n + i]).collect();
    let grouped: Vec<_> = (0..2 * n).collect();
    let f = |m: u32| (m & (m >> n)) != 0;
    (size(&paired, f), size(&grouped, f))
}

pub fn demo(task: &str) {
    match task {
        "1" => println!(
            "Большинство  {}\nПолином      {}",
            table(majority),
            table(polynomial)
        ),
        "2" => {
            let ones = |g: bool| {
                (0..16)
                    .filter(|&i| if g { dnf(i).1 } else { dnf(i).0 })
                    .collect::<Vec<_>>()
            };
            println!(
                "Единицы f с доопределёнными X  {:?}\nЕдиницы g  {:?}",
                ones(false),
                ones(true)
            );
        }
        "3" => println!(
            "Выход шести NAND  {}\nБольшинство       {}",
            table(gates),
            table(majority)
        ),
        "4" => {
            println!(
                "ROBDD (большинство, два порядка селектора, XOR)  {:?}",
                counts()
            );
            println!("Три пары, по парам и по группам  {:?}", pairs(3));
        }
        _ => unreachable!(),
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn majority_in_three_bases() {
        for i in 0..8 {
            let (x, y, z) = bits(i);
            assert_eq!(majority(i), (x && y) || (z && (x || y)));
            assert_eq!(majority(i), polynomial(i));
            assert_eq!(majority(i), gates(i));
        }
    }
    #[test]
    fn maps_agree_with_specification() {
        for i in 0..16 {
            if ![3, 11, 15].contains(&i) {
                assert_eq!(dnf(i).0, [0, 1, 2, 5, 6, 7, 8, 9, 10, 14].contains(&i));
            }
            assert_eq!(dnf(i).1, [0, 1, 2, 3, 4, 7, 9, 10].contains(&i));
        }
    }
    #[test]
    fn order_changes_bdd_size() {
        assert_eq!(counts(), [4, 3, 5, 5]);
        for n in 1..=5 {
            assert_eq!(pairs(n), (2 * n, (1 << (n + 1)) - 2));
        }
    }
}
