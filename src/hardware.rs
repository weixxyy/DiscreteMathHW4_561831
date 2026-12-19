//! № 10 и бонусы A.4, C. В таблицах символ слева соответствует адресу 0.
fn add(a: usize, b: usize, mut carry: usize) -> usize {
    let mut out = 0;
    for i in 0..4 {
        let addr = 8 * ((a >> i) & 1) + 4 * ((b >> i) & 1) + 2 * carry;
        out |= usize::from(b"0011110011000011"[addr] - b'0') << i;
        carry = usize::from(b"0000001100111111"[addr] - b'0');
    }
    out | (carry << 4)
}
fn compare(a: usize, b: usize) -> (bool, bool) {
    let (ah, bh, al, bl) = (a >> 2, b >> 2, a & 3, b & 3);
    (ah == bh && al == bl, ah < bh || ah == bh && al < bl)
}
pub fn processor() {
    println!("1011 + 0110 = {:05b}", add(11, 6, 0));
    let (eq, lt) = compare(11, 6);
    println!("Равны: {eq}, первое меньше: {lt}");
}

// A.4. Проверка готовой аппаратной реализации по эталонной таблице.
const LUTS: [&[u8; 16]; 4] = [
    b"0101100110100110",
    b"0011001011100101",
    b"1110000101101100",
    b"1001101101110000",
];
fn read_luts(address: usize) -> u8 {
    LUTS.iter()
        .enumerate()
        .map(|(i, row)| (row[address] - b'0') << i)
        .sum()
}
pub fn check_luts() {
    let reference = [12, 5, 6, 11, 9, 0, 10, 13, 3, 14, 15, 8, 4, 7, 1, 2];
    let actual = std::array::from_fn(read_luts);
    assert_eq!(actual, reference);
    println!(
        "Четыре LUT4 совпали с таблицей на всех {} адресах.",
        actual.len()
    );
}

// C. Порядок сигналов RegWrite, MemRead, MemWrite, ALUSrc, Branch.
fn signals(op: u32) -> String {
    let (u, v, w) = (op & 64 != 0, op & 32 != 0, op & 16 != 0);
    [!v || w, !v && !w, !u && v && !w, !u && (!v || !w), u]
        .into_iter()
        .map(|x| if x { '1' } else { '0' })
        .collect()
}
fn fields(x: u32) -> (i32, u32, u32, u32, u32) {
    (
        (x as i32) >> 20,
        (x >> 15) & 31,
        (x >> 12) & 7,
        (x >> 7) & 31,
        x & 127,
    )
}
pub fn riscv() {
    let x = 0x00832283;
    let (imm, rs, funct, rd, op) = fields(x);
    assert_eq!((funct, op), (2, 3));
    println!("0x{x:08X} → lw x{rd}, {imm}(x{rs}) → {}", signals(op));
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn adder_and_comparator() {
        for a in 0..16 {
            for b in 0..16 {
                for c in 0..2 {
                    assert_eq!(add(a, b, c), a + b + c);
                }
                assert_eq!(compare(a, b), (a == b, a < b));
            }
        }
    }
    #[test]
    fn reference_outputs() {
        check_luts();
    }
    #[test]
    fn instruction_fields_and_control() {
        for (opcode, want) in [
            (0x33, "10000"),
            (0x13, "10010"),
            (0x03, "11010"),
            (0x23, "00110"),
            (0x63, "00001"),
        ] {
            assert_eq!(signals(opcode), want);
        }
        assert_eq!(fields(0x00832283), (8, 6, 2, 5, 3));
        assert_eq!(fields(0xff832283).0, -8);
    }
}
