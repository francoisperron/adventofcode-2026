use itertools::Itertools;
use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap, VecDeque};

type Point = (isize, isize);

const DIRECTIONS: [Point; 4] = [(0, -1), (1, 0), (0, 1), (-1, 0)];

pub struct MovementGraph {
    transitions: Vec<[usize; 4]>,
    robots: Vec<usize>,
    shelters: Vec<usize>,
}

impl MovementGraph {
    pub fn from(input: &str) -> Self {
        let mut cells = input
            .lines()
            .enumerate()
            .flat_map(|(y, line)| line.chars().enumerate().map(move |(x, cell)| ((x as isize, y as isize), cell)))
            .filter(|(_, cell)| *cell != '#')
            .collect::<Vec<_>>();
        cells.sort_unstable();

        let index_of = cells.iter().enumerate().map(|(index, (position, _))| (*position, index)).collect::<HashMap<_, _>>();
        let transitions = cells
            .iter()
            .enumerate()
            .map(|(index, ((x, y), _))| DIRECTIONS.map(|(dx, dy)| index_of.get(&(x + dx, y + dy)).copied().unwrap_or(index)))
            .collect();
        let robots = cells.iter().positions(|(_, cell)| *cell == '@');
        let shelters = cells.iter().positions(|(_, cell)| *cell == 'S');
        let (robots, shelters) = robots.zip(shelters).unzip();

        Self { transitions, robots, shelters }
    }

    pub fn take_shelter_together(&self) -> usize {
        let distances_to_shelters = self.shelters.iter().map(|shelter| self.distances_to(*shelter)).collect::<Vec<_>>();
        let heuristic = |state: &[usize]| {
            state
                .iter()
                .zip(&distances_to_shelters)
                .map(|(position, distances)| distances[*position])
                .max()
                .unwrap_or(0)
        };

        let mut to_visit = BinaryHeap::from([Reverse((heuristic(&self.robots), Reverse(0), self.robots.clone()))]);
        let mut best_cost = HashMap::from([(self.robots.clone(), 0)]);

        while let Some(Reverse((_, Reverse(cost), positions))) = to_visit.pop() {
            if positions == self.shelters {
                return cost;
            }
            if best_cost[&positions] < cost {
                continue;
            }

            for next_positions in self.next_states(&positions) {
                let next_cost = cost + 1;
                let estimate = heuristic(&next_positions);
                if estimate == usize::MAX || best_cost.get(&next_positions).is_some_and(|known_cost| *known_cost <= next_cost) {
                    continue;
                }
                best_cost.insert(next_positions.clone(), next_cost);
                to_visit.push(Reverse((next_cost + estimate, Reverse(next_cost), next_positions)));
            }
        }
        usize::MAX
    }

    fn next_states<'a>(&'a self, positions: &'a [usize]) -> impl Iterator<Item = Vec<usize>> + 'a {
        (0..DIRECTIONS.len()).map(move |direction| positions.iter().map(|position| self.transitions[*position][direction]).collect())
    }

    fn distances_to(&self, end: usize) -> Vec<usize> {
        let mut distances = vec![usize::MAX; self.transitions.len()];
        let mut to_visit = VecDeque::from([end]);
        distances[end] = 0;

        while let Some(position) = to_visit.pop_front() {
            for &next_position in &self.transitions[position] {
                if distances[next_position] == usize::MAX {
                    distances[next_position] = distances[position] + 1;
                    to_visit.push_back(next_position);
                }
            }
        }
        distances
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn pairs_sorted_robots_and_shelters() {
        let graph = MovementGraph::from("########\n#.@S...#\n#S....@#\n########");

        assert_eq!((graph.robots, graph.shelters), (vec![2, 11], vec![1, 4]));
    }

    #[test]
    fn finds_shortest_synchronized_paths() {
        for input in ["@..S", "#SS@.@", "@S.S@"] {
            let graph = MovementGraph::from(input);
            assert_eq!(graph.take_shelter_together(), baseline_search(&graph), "input: {input}");
        }
    }

    #[test]
    fn uses_each_robots_paired_shelter() {
        let graph = MovementGraph::from("@..S....S");

        assert_eq!(graph.take_shelter_together(), 3);
    }

    #[test]
    fn returns_max_when_a_shelter_is_unreachable() {
        assert_eq!(MovementGraph::from("@#S").take_shelter_together(), usize::MAX);
    }

    #[test]
    fn returns_zero_when_there_are_no_robot_shelter_pairs() {
        assert_eq!(MovementGraph::from("...").take_shelter_together(), 0);
    }

    #[test]
    fn returns_max_when_individually_reachable_shelters_cannot_be_reached_together() {
        let graph = MovementGraph::from("#####\n#@#S#\n#.#.#\n#S#@#\n#####");

        assert_eq!(graph.take_shelter_together(), usize::MAX);
    }

    #[test]
    fn optimized_search_matches_breadth_first_search_on_small_regions() {
        for input in ["@..S\n....\n@..S", "@..S\n.#..\n@..S\n....\n@..S", "@..S\n....\n@..S\n....\n@..S\n....\n@..S"] {
            let graph = MovementGraph::from(input);
            assert_eq!(graph.take_shelter_together(), baseline_search(&graph), "input: {input}");
        }
    }

    fn baseline_search(graph: &MovementGraph) -> usize {
        let mut to_visit = VecDeque::from([(graph.robots.clone(), 0)]);
        let mut visited = HashSet::from([graph.robots.clone()]);

        while let Some((positions, steps)) = to_visit.pop_front() {
            if positions == graph.shelters {
                return steps;
            }
            for next in graph.next_states(&positions) {
                if visited.insert(next.clone()) {
                    to_visit.push_back((next, steps + 1));
                }
            }
        }
        usize::MAX
    }
}
