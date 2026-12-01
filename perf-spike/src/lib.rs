/// Stand-in for a server hot path: rotate-xor hash (not foldable to a closed form).
pub fn work(n: u64) -> u64 {
    let mut acc = 0u64;
    let reps = if cfg!(feature = "slow") { 2 } else { 1 };
    for _ in 0..reps {
        for i in 0..n {
            acc = acc.rotate_left(5) ^ i.wrapping_mul(0x9E37_79B9_7F4A_7C15);
        }
    }
    acc
}
