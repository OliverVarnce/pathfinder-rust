use std::cmp::Reverse;
use std::collections::BinaryHeap;
use std::num::NonZeroUsize;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::thread;

/// One shortest path between two islands.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ShortestPath {
    /// Island indices from the start of the path to its end.
    pub nodes: Vec<usize>,
    pub distance: u64,
}

/// Finds all shortest paths for every pair of islands `(i, j)` with `i < j`.
///
/// The result is ordered by start, end, and then lexicographically by route.
/// The search runs in parallel on all available cores.
pub fn all_shortest_paths(weights: &[Vec<Option<u64>>]) -> Vec<ShortestPath> {
    let threads = thread::available_parallelism().map_or(1, NonZeroUsize::get);
    all_shortest_paths_with(weights, threads)
}

/// Same as [`all_shortest_paths`], but with a given number of threads.
///
/// Each thread takes the next unprocessed source island, so the load
/// is balanced. The order of the result does not depend on
/// the number of threads.
fn all_shortest_paths_with(weights: &[Vec<Option<u64>>], threads: usize) -> Vec<ShortestPath> {
    let n = weights.len();
    let next_src = AtomicUsize::new(0);

    let worker = || {
        let mut done = Vec::new();
        loop {
            let src = next_src.fetch_add(1, Ordering::Relaxed);
            if src >= n {
                return done;
            }
            done.push((src, paths_from(weights, src)));
        }
    };

    let mut by_source: Vec<(usize, Vec<ShortestPath>)> = thread::scope(|scope| {
        let handles: Vec<_> = (0..threads.clamp(1, n.max(1)))
            .map(|_| scope.spawn(worker))
            .collect();
        handles
            .into_iter()
            .flat_map(|h| h.join().expect("path search thread panicked"))
            .collect()
    });

    by_source.sort_unstable_by_key(|&(src, _)| src);
    by_source.into_iter().flat_map(|(_, paths)| paths).collect()
}

/// All shortest paths from `src` to islands with a greater index.
fn paths_from(weights: &[Vec<Option<u64>>], src: usize) -> Vec<ShortestPath> {
    let mut result = Vec::new();
    let (dist, preds) = shortest_tree(weights, src);

    for (dst, &d) in dist.iter().enumerate().skip(src + 1) {
        if d == u64::MAX {
            continue; // islands are not connected
        }
        let mut routes = Vec::new();
        enumerate(dst, src, &preds, &mut vec![dst], &mut routes);
        routes.sort();

        for nodes in routes {
            result.push(ShortestPath { nodes, distance: d });
        }
    }
    result
}

/// Dijkstra's algorithm from `src`. Returns distances and, for each node,
/// every predecessor through which the shortest distance is reached.
fn shortest_tree(weights: &[Vec<Option<u64>>], src: usize) -> (Vec<u64>, Vec<Vec<usize>>) {
    let n = weights.len();
    let mut dist = vec![u64::MAX; n];
    let mut preds: Vec<Vec<usize>> = vec![Vec::new(); n];

    dist[src] = 0;
    let mut heap = BinaryHeap::new();
    heap.push(Reverse((0u64, src)));

    while let Some(Reverse((d, u))) = heap.pop() {
        if d > dist[u] {
            continue; // stale queue entry
        }
        for v in 0..n {
            let Some(w) = weights[u][v] else { continue };
            // a path longer than u64::MAX cannot be represented, so skip it
            let Some(nd) = d.checked_add(w) else { continue };
            if nd < dist[v] {
                dist[v] = nd;
                preds[v].clear();
                preds[v].push(u);
                heap.push(Reverse((nd, v)));
            } else if nd == dist[v] {
                preds[v].push(u);
            }
        }
    }
    (dist, preds)
}

/// Walks every path from `node` back to `src` through `preds`.
/// `tail` holds the current path in reverse order (from the end to `node`).
fn enumerate(
    node: usize,
    src: usize,
    preds: &[Vec<usize>],
    tail: &mut Vec<usize>,
    out: &mut Vec<Vec<usize>>,
) {
    if node == src {
        let mut path = tail.clone();
        path.reverse();
        out.push(path);
        return;
    }
    for &p in &preds[node] {
        tail.push(p);
        enumerate(p, src, preds, tail, out);
        tail.pop();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn graph(n: usize, edges: &[(usize, usize, u64)]) -> Vec<Vec<Option<u64>>> {
        let mut w = vec![vec![None; n]; n];
        for &(a, b, d) in edges {
            w[a][b] = Some(d);
            w[b][a] = Some(d);
        }
        w
    }

    #[test]
    fn finds_all_equal_shortest_paths() {
        // 0 - 1 - 3 and 0 - 2 - 3 have the same length, 2
        let w = graph(4, &[(0, 1, 1), (1, 3, 1), (0, 2, 1), (2, 3, 1)]);
        let paths = all_shortest_paths(&w);
        let to_3: Vec<_> = paths
            .iter()
            .filter(|p| p.nodes[0] == 0 && *p.nodes.last().unwrap() == 3)
            .collect();
        assert_eq!(to_3.len(), 2);
        assert_eq!(to_3[0].nodes, vec![0, 1, 3]);
        assert_eq!(to_3[1].nodes, vec![0, 2, 3]);
        assert!(to_3.iter().all(|p| p.distance == 2));
    }

    #[test]
    fn skips_unreachable_pairs() {
        let w = graph(3, &[(0, 1, 5)]);
        let paths = all_shortest_paths(&w);
        assert_eq!(paths.len(), 1);
        assert_eq!(paths[0].nodes, vec![0, 1]);
        assert_eq!(paths[0].distance, 5);
    }

    #[test]
    fn result_does_not_depend_on_thread_count() {
        // 4x4 grid: many equal routes and enough sources to keep threads busy
        let mut edges = Vec::new();
        for i in 0..16 {
            if i % 4 != 3 {
                edges.push((i, i + 1, 1));
            }
            if i < 12 {
                edges.push((i, i + 4, 1));
            }
        }
        let w = graph(16, &edges);
        let expected = all_shortest_paths_with(&w, 1);

        // 0 threads means 1; more threads than islands is also allowed
        for threads in [0, 2, 3, 8, 64] {
            assert_eq!(all_shortest_paths_with(&w, threads), expected, "{threads}");
        }
        assert_eq!(all_shortest_paths(&w), expected);

        let keys: Vec<_> = expected
            .iter()
            .map(|p| (p.nodes[0], *p.nodes.last().unwrap(), p.nodes.clone()))
            .collect();
        assert!(keys.is_sorted());
    }

    #[test]
    fn empty_graph_has_no_paths() {
        assert!(all_shortest_paths(&[]).is_empty());
    }

    #[test]
    fn prefers_shorter_detour_over_direct_edge() {
        let w = graph(3, &[(0, 2, 10), (0, 1, 1), (1, 2, 1)]);
        let paths = all_shortest_paths(&w);
        assert_eq!(paths[1].nodes, vec![0, 1, 2]);
        assert_eq!(paths[1].distance, 2);
    }

    #[test]
    fn ignores_routes_longer_than_u64() {
        let w = graph(3, &[(0, 1, u64::MAX - 1), (1, 2, u64::MAX - 1)]);
        let ends: Vec<_> = all_shortest_paths(&w)
            .into_iter()
            .map(|p| p.nodes)
            .collect();
        assert_eq!(ends, vec![vec![0, 1], vec![1, 2]]);
    }
}
