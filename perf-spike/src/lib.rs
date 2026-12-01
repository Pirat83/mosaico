/// Stand-in for a server hot path: sum of squares.
pub fn work(n: u64) -> u64 {
    let mut acc = 0u64;
    let reps = if cfg!(feature = "slow") { 2 } else { 1 };
    for _ in 0..reps {
        for i in 0..n {
            acc = acc.wrapping_add(i.wrapping_mul(i));
        }
    }
    acc
}
