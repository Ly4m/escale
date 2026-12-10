/// A xorshift64 generator. The app seeds it from the clock, tests from fixed
/// numbers.
#[derive(Clone, Debug)]
pub struct Dice {
    state: u64,
}

impl Dice {
    /// Seeds the generator. A zero seed would stay zero forever, so it is
    /// replaced by a fixed non-zero one.
    pub fn new(seed: u64) -> Self {
        Dice {
            state: if seed == 0 {
                0x9E37_79B9_7F4A_7C15
            } else {
                seed
            },
        }
    }

    /// The next number. Takes the high half of the state, the better mixed one.
    pub fn roll(&mut self) -> u32 {
        let mut x = self.state;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.state = x;
        (x >> 32) as u32
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn same_seed_same_rolls() {
        let mut a = Dice::new(42);
        let mut b = Dice::new(42);
        for _ in 0..20 {
            assert_eq!(a.roll(), b.roll());
        }
    }

    #[test]
    fn different_seeds_differ() {
        let mut a = Dice::new(1);
        let mut b = Dice::new(2);
        let rolls_a: Vec<u32> = (0..8).map(|_| a.roll()).collect();
        let rolls_b: Vec<u32> = (0..8).map(|_| b.roll()).collect();
        assert_ne!(rolls_a, rolls_b);
    }

    #[test]
    fn zero_seed_still_moves() {
        let mut dice = Dice::new(0);
        let rolls: Vec<u32> = (0..8).map(|_| dice.roll()).collect();
        assert!(rolls.windows(2).any(|w| w[0] != w[1]));
        assert_ne!(dice.state, 0);
    }
}
