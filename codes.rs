//! № 8–9. Нумерация позиций Хэмминга начинается слева с 1.
type Packet = [bool; 72];

fn syndrome(bits: &[bool]) -> usize {
    bits.iter()
        .enumerate()
        .fold(0, |sum, (i, &b)| if b { sum ^ (i + 1) } else { sum })
}
fn encode(mut data: u64) -> Packet {
    let mut packet = [false; 72];
    for i in 1usize..=71 {
        if !i.is_power_of_two() {
            packet[i - 1] = data & 1 != 0;
            data >>= 1;
        }
    }
    let s = syndrome(&packet[..71]);
    for j in 0..7 {
        let i = 1 << j;
        packet[i - 1] = s & i != 0;
    }
    packet[71] = parity(&packet);
    packet
}
fn parity(packet: &Packet) -> bool {
    packet.iter().fold(false, |sum, &b| sum ^ b)
}
fn decode(mut packet: Packet) -> Result<(u64, Option<usize>), usize> {
    let s = syndrome(&packet[..71]);
    // SECDED при допущении о не более чем двух искажениях.
    let corrected = match (s, parity(&packet)) {
        (0, false) => None,
        (0, true) => Some(72),
        (1..=71, true) => Some(s),
        _ => return Err(s),
    };
    if let Some(i) = corrected {
        packet[i - 1] ^= true;
    }
    let mut data = 0;
    for i in (1usize..=71).rev() {
        if !i.is_power_of_two() {
            data = (data << 1) | u64::from(packet[i - 1]);
        }
    }
    Ok((data, corrected))
}
fn received() -> Packet {
    let input = b"111000111010010001000001010100000001001010001011000010100100100011100101";
    (*input).map(|c| c == b'1')
}
fn hamming7(n: u8) -> usize {
    let bits: [bool; 7] = std::array::from_fn(|i| n & (64 >> i) != 0);
    syndrome(&bits)
}
pub fn telemetry() {
    let short = 0b0110111;
    let pos = hamming7(short);
    println!(
        "Хэмминг (7,4). Синдром {pos}, исправленное слово {:07b}",
        short ^ (128 >> pos)
    );
    let first = received();
    let (data, bit) = decode(first).expect("В пакете I одна ошибка");
    println!(
        "Пакет I. Исправлен бит {}, сообщение {}",
        bit.unwrap(),
        String::from_utf8_lossy(&data.to_be_bytes())
    );
    let mut second = first;
    second[29] ^= true;
    let s = decode(second).expect_err("В пакете II две ошибки");
    println!("Пакет II. Синдром {s}, двойная ошибка, исправление отклонено.");
    let sent = encode(data);
    let groups = sent
        .chunks(8)
        .map(|chunk| {
            chunk
                .iter()
                .map(|&b| if b { '1' } else { '0' })
                .collect::<String>()
        })
        .collect::<Vec<_>>();
    println!("Передано  {}", groups.join(" "));
}

// RM(1,3). Старший бит сообщения — свободный коэффициент.
fn rm(m: u8) -> u8 {
    (0u8..8).fold(0, |word, x| {
        let bit = (m >> 3) ^ ((m & x).count_ones() as u8 & 1);
        (word << 1) | bit
    })
}
fn distances(r: u8) -> [u32; 16] {
    std::array::from_fn(|m| (rm(m as u8) ^ r).count_ones())
}
fn nearest(r: u8) -> (u32, Vec<u8>) {
    let ds = distances(r);
    let best = *ds.iter().min().unwrap();
    (best, (0..16).filter(|&m| ds[m as usize] == best).collect())
}
pub fn mariner() {
    for r in [0b10111001, 0b10110001] {
        let (d, ms) = nearest(r);
        let answers = ms.iter().map(|m| format!("{m:04b}")).collect::<Vec<_>>();
        println!("{r:08b} → расстояние {d}, сообщения {}", answers.join(", "));
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    const DATA: u64 = 0x4E49_4345_2054_5259;
    #[test]
    fn known_packets() {
        let mut p = received();
        assert_eq!(decode(p), Ok((DATA, Some(20))));
        p[29] ^= true;
        assert_eq!(decode(p), Err(10));
        p[9] ^= true;
        assert_eq!(syndrome(&p[..71]), 0);
        assert_eq!(
            p.into_iter()
                .zip(encode(DATA))
                .filter(|(x, y)| x != y)
                .count(),
            3
        );
    }
    #[test]
    fn all_single_and_double_errors() {
        let sent = encode(DATA);
        assert_eq!(decode(sent), Ok((DATA, None)));
        for i in 0..72 {
            let mut p = sent;
            p[i] ^= true;
            assert_eq!(decode(p), Ok((DATA, Some(i + 1))));
            for j in i + 1..72 {
                let mut q = p;
                q[j] ^= true;
                assert!(decode(q).is_err(), "Позиции {} и {}", i + 1, j + 1);
            }
        }
    }
    #[test]
    fn weight_distributions() {
        let mut h = [0; 8];
        for w in 0..128u8 {
            if hamming7(w) == 0 {
                h[w.count_ones() as usize] += 1;
            }
        }
        assert_eq!(h, [1, 0, 0, 7, 7, 0, 0, 1]);
        assert_eq!(hamming7(0b0110111), 5);
        assert_eq!(hamming7(0b0110011), 0);
        let mut r = [0; 9];
        for m in 0..16 {
            r[rm(m).count_ones() as usize] += 1;
        }
        assert_eq!(r, [1, 0, 0, 0, 14, 0, 0, 0, 1]);
    }
    #[test]
    fn nearest_preserves_ties() {
        assert_eq!(rm(11), 0b10011001);
        assert_eq!(nearest(0b10111001), (1, vec![11]));
        assert_eq!(nearest(0b10110001), (2, vec![2, 11, 12, 13]));
        let mut hist = [0; 9];
        for d in distances(0b10110001) {
            hist[d as usize] += 1;
        }
        assert_eq!(hist, [0, 0, 4, 0, 8, 0, 4, 0, 0]);
    }
}
