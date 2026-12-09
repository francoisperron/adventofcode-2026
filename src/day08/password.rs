#[derive(Debug)]
pub struct Password {
    value: Vec<u8>,
    length: usize,
}

impl Password {
    pub fn new(seed: &str) -> Password {
        Password { value: seed.as_bytes().to_vec(), length: seed.len() }
    }

    pub fn extract(&self, start: usize, length: usize) -> String {
        let start = start - 1;
        (start..start + length).map(|position| self.char_at(position) as char).collect()
    }

    fn char_at(&self, position: usize) -> u8 {
        if position < self.length { self.value[position] } else { self.char_at(self.source(position)) }
    }

    fn source(&self, position: usize) -> usize {
        if position < self.length {
            return position;
        }
        let t = position - self.length;
        let k = (1 + 8 * t).isqrt().div_ceil(2);
        2 * k - 2 - (t - k * (k - 1) / 2)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_origin_position_for_each_wanted_char() {
        let p = Password::new("abcde");

        // seed positions are their own source
        assert_eq!(p.source(0), 0);
        assert_eq!(p.source(4), 4);

        // block k copies positions 2k-2 down to k-1 (k chars, reversed)
        assert_eq!(p.source(5), 0); // block 1: 0
        assert_eq!(p.source(6), 2); // block 2: 2, 1
        assert_eq!(p.source(7), 1);
        assert_eq!(p.source(8), 4); // block 3: 4, 3, 2
        assert_eq!(p.source(9), 3);
        assert_eq!(p.source(10), 2);

        // block boundary: 59 ends block 10, 60 starts block 11
        assert_eq!(p.source(59), 9);
        assert_eq!(p.source(60), 20);
        assert_eq!(p.source(61), 19);
    }

    #[test]
    fn extracts_password() {
        assert_eq!(Password::new("abcde").extract(60, 8), "dceacbed");
    }
}
