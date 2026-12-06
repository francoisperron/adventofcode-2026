use crate::toolbox::{Position, bfs};
use std::collections::{HashMap, HashSet};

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
        let corners = self.corners();
        bfs(&self.grid, corners).into_iter().max_by_key(|&(_, d)| d).map(|(id, _)| id).unwrap()
    }

    pub fn locate(&self, pattern: &[(usize, Position)], id: usize) -> Position {
        let coords = self.canonical_coords();
        let (id0, target0) = pattern[0];
        TRANSFORMATIONS
            .iter()
            .find_map(|transform| {
                let offset = target0 - transform(coords[&id0]);
                pattern
                    .iter()
                    .all(|&(i, target)| transform(coords[&i]) + offset == target)
                    .then(|| transform(coords[&id]) + offset)
            })
            .unwrap()
    }

    fn canonical_coords(&self) -> HashMap<usize, Position> {
        let corners = self.corners();

        let corner = *corners.iter().min().unwrap();
        let da = bfs(&self.grid, [corner]);

        let adjacent_corner = *corners.iter().filter(|&&c| c != corner).min_by_key(|&&c| da[&c]).unwrap();
        let width = da[&adjacent_corner];
        let db = bfs(&self.grid, [adjacent_corner]);

        self.grid
            .keys()
            .map(|&id| {
                let x = (da[&id] + width - db[&id]) / 2;
                let y = (da[&id] + db[&id] - width) / 2;
                (id, Position::new(x as isize, y as isize))
            })
            .collect()
    }

    fn corners(&self) -> Vec<usize> {
        self.grid.iter().filter(|(_, ends)| ends.len() == 2).map(|(&id, _)| id).collect()
    }
}

const TRANSFORMATIONS: [fn(Position) -> Position; 8] = [
    |p| Position::new(p.x, p.y),
    |p| Position::new(-p.y, p.x),
    |p| Position::new(-p.x, -p.y),
    |p| Position::new(p.y, -p.x),
    |p| Position::new(-p.x, p.y),
    |p| Position::new(p.y, p.x),
    |p| Position::new(p.x, -p.y),
    |p| Position::new(-p.y, -p.x),
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn creates_grid() {
        let lights = Lights::from("1-2,3\n2-4");
        assert_eq!(lights.grid, HashMap::from([(1, HashSet::from([2, 3])), (2, HashSet::from([1, 4])), (3, HashSet::from([1])), (4, HashSet::from([2]))]));
    }

    #[test]
    fn computes_canonical_coords() {
        let lights = Lights::from("7-8\n6-9,8\n1-4,6\n5-7,6,2\n9-2,4\n3-1\n8-3");
        let coords = lights.canonical_coords();
        let corners: HashSet<Position> = [2, 3, 4, 7].iter().map(|id| coords[id]).collect();
        assert_eq!(corners, HashSet::from([Position::new(0, 0), Position::new(2, 0), Position::new(0, 2), Position::new(2, 2)]));
        assert_eq!(coords[&6], Position::new(1, 1));
    }
}
