use std::collections::{HashMap, HashSet, VecDeque};
use std::hash::Hash;

pub fn bfs<T: Copy + Eq + Hash>(graph: &HashMap<T, HashSet<T>>, starts: impl IntoIterator<Item = T>) -> HashMap<T, usize> {
    let mut queue: VecDeque<T> = starts.into_iter().collect();
    let mut distances: HashMap<T, usize> = queue.iter().map(|&s| (s, 0)).collect();
    while let Some(start) = queue.pop_front() {
        let d = distances[&start];
        for &end in &graph[&start] {
            distances.entry(end).or_insert_with(|| {
                queue.push_back(end);
                d + 1
            });
        }
    }
    distances
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bfs_computes_distances() {
        let graph = HashMap::from([(1, HashSet::from([2])), (2, HashSet::from([1, 3])), (3, HashSet::from([2]))]);
        assert_eq!(bfs(&graph, [1]), HashMap::from([(1, 0), (2, 1), (3, 2)]));
        assert_eq!(bfs(&graph, [1, 3]), HashMap::from([(1, 0), (2, 1), (3, 0)]));
    }
}
