#[derive(Debug, Clone, Copy, PartialOrd, Ord, PartialEq, Eq)]
pub struct Range(pub isize, pub isize);

impl Range {
    pub fn new(start: isize, end: isize) -> Self {
        Self(start, end)
    }

    pub fn intersect(&self, other: &Self) -> Option<Self> {
        let start = self.0.max(other.0);
        let end = self.1.min(other.1);
        (start <= end).then_some(Self(start, end))
    }

    pub fn merge(mut ranges: Vec<Range>) -> Vec<Range> {
        ranges.sort_unstable();

        ranges.into_iter().fold(Vec::new(), |mut acc, range| {
            match acc.last_mut() {
                Some(last) if range.0 <= last.1 + 1 => {
                    last.1 = last.1.max(range.1);
                }
                _ => acc.push(range),
            }
            acc
        })
    }

    pub fn size(&self) -> isize {
        self.1 - self.0 + 1
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn intersects_overlapping_ranges() {
        let range1 = Range::new(1, 5);
        let range2 = Range::new(3, 7);
        let intersection = range1.intersect(&range2);

        assert_eq!(intersection, Some(Range::new(3, 5)));
    }

    #[test]
    fn does_not_intersects_not_overlapping_ranges() {
        let range1 = Range::new(1, 5);
        let range2 = Range::new(6, 10);
        let intersection = range1.intersect(&range2);

        assert_eq!(intersection, None);
    }

    #[test]
    fn merges_ranges() {
        let ranges = vec![Range::new(1, 5), Range::new(3, 7), Range::new(9, 12)];
        let merged = Range::merge(ranges);

        assert_eq!(merged, vec![Range::new(1, 7), Range::new(9, 12)]);
    }
}
