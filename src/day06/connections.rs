use std::collections::{HashMap, HashSet, VecDeque};

pub struct Lights {
    pub grid: HashMap<usize, HashSet<usize>>,
}

impl From<&str> for Lights {
    fn from(input: &str) -> Lights {
        let mut grid: HashMap<usize, HashSet<usize>> = HashMap::new();
        for line in input.lines() {
            let (id, ends) = line.split_once('-').unwrap();
            let id = id.parse().unwrap();
            for end_id in ends.split(',').map(|s| s.parse().unwrap()) {
                grid.entry(id).or_default().insert(end_id);
                grid.entry(end_id).or_default().insert(id);
            }
        }
        Lights { grid }
    }
}

impl Lights {
    pub fn middle_light_id(&self) -> usize {
        let mut queue: VecDeque<usize> = self.grid.iter().filter(|(_, ends)| ends.len() == 2).map(|(&id, _)| id).collect();
        let mut seen: HashSet<usize> = queue.iter().copied().collect();
        let mut last = *queue.front().unwrap();
        while let Some(id) = queue.pop_front() {
            last = id;
            for &n in &self.grid[&id] {
                if seen.insert(n) {
                    queue.push_back(n);
                }
            }
        }
        last
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn creates_grid() {
        let lights = Lights::from("1-2,3\n2-4");
        assert_eq!(lights.grid, HashMap::from([(1, HashSet::from([2, 3])), (2, HashSet::from([1, 4])), (3, HashSet::from([1])), (4, HashSet::from([2]))]));
    }
}
