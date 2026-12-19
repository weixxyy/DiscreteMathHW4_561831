//! № 7. Митер равен 1, если выходы сравниваемых схем различаются.
use crate::sat::Cnf;
fn miter(fixed: bool) -> Cnf {
    let mut clauses = vec![vec![-5]]; // Провод 5 всегда равен нулю.
    if fixed {
        clauses.push(vec![13]);
        for i in 0..4 {
            let (a, b, y) = (i + 1, if i < 3 { 13 } else { 5 }, 14 + i);
            clauses.extend([vec![a, -y], vec![b, -y], vec![-a, -b, y]]); // AND с маской 0111
        }
    }
    for (i, a) in (0..4).zip([1, 2, 3, 5]) {
        let (b, y) = (if fixed { 14 + i } else { 1 + i }, 6 + i);
        clauses.extend([
            vec![a, b, -y],
            vec![-a, -b, -y],
            vec![a, -b, y],
            vec![-a, b, y],
        ]); // XOR
    }
    for (a, b, y) in [(6, 7, 10), (8, 9, 11), (10, 11, 12)] {
        clauses.extend([vec![-a, y], vec![-b, y], vec![a, b, -y]]); // OR
    }
    clauses.push(vec![12]);
    Cnf {
        vars: if fixed { 17 } else { 12 },
        clauses,
    }
}
pub fn examples() -> [(&'static str, Cnf); 2] {
    [("miter", miter(false)), ("fixed", miter(true))]
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn all_four_bit_inputs() {
        for fixed in [false, true] {
            for x in 0..16 {
                let mut f = miter(fixed);
                for i in 1..=4 {
                    f.clauses
                        .push(vec![if x & (1 << (i - 1)) != 0 { i } else { -i }]);
                }
                assert_eq!(f.solve().is_some(), !fixed && x >= 8);
            }
        }
    }
    #[test]
    fn shift_and_mask() {
        for n in 1..=16 {
            for x in 0..1u32 << n {
                assert_eq!(((x << 1) % (1 << n)) >> 1, x & ((1 << (n - 1)) - 1));
            }
        }
    }
}
