use crate::input::Graph;
use crate::paths::ShortestPath;
use std::fmt::Write;

const SEPARATOR: &str = "========================================";

/// Builds the report text for all shortest paths.
pub fn render(graph: &Graph, paths: &[ShortestPath]) -> String {
    let mut out = String::new();

    if paths.is_empty() {
        out.push_str("paths == 0 (NULL)\n");
        return out;
    }

    for path in paths {
        let name = |i: usize| graph.islands[i].as_str();
        let first = *path.nodes.first().expect("a path has at least one node");
        let last = *path.nodes.last().expect("a path has at least one node");

        let _ = writeln!(out, "{SEPARATOR}");
        let _ = writeln!(out, "Path: {} -> {}", name(first), name(last));

        let route: Vec<&str> = path.nodes.iter().map(|&i| name(i)).collect();
        let _ = writeln!(out, "Route: {}", route.join(" -> "));

        let _ = writeln!(out, "Distance: {}", distance_text(graph, path));
        let _ = writeln!(out, "{SEPARATOR}");
    }
    out
}

/// For multi-segment paths, shows the addends: `2 + 3 = 5`.
fn distance_text(graph: &Graph, path: &ShortestPath) -> String {
    if path.nodes.len() <= 2 {
        return path.distance.to_string();
    }
    let parts: Vec<String> = path
        .nodes
        .windows(2)
        .map(|pair| {
            graph.weights[pair[0]][pair[1]]
                .expect("a path segment must exist in the graph")
                .to_string()
        })
        .collect();
    format!("{} = {}", parts.join(" + "), path.distance)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn renders_single_and_multi_segment_paths() {
        let graph = Graph {
            islands: vec!["A".into(), "B".into(), "C".into()],
            weights: vec![
                vec![None, Some(2), Some(3)],
                vec![Some(2), None, Some(4)],
                vec![Some(3), Some(4), None],
            ],
        };
        let paths = vec![
            ShortestPath {
                nodes: vec![0, 1],
                distance: 2,
            },
            ShortestPath {
                nodes: vec![0, 1, 2],
                distance: 6,
            },
        ];
        let text = render(&graph, &paths);
        assert!(text.contains("Path: A -> B\nRoute: A -> B\nDistance: 2\n"));
        assert!(text.contains("Path: A -> C\nRoute: A -> B -> C\nDistance: 2 + 4 = 6\n"));
    }

    #[test]
    fn empty_result_prints_message() {
        let graph = Graph {
            islands: vec![],
            weights: vec![],
        };
        assert_eq!(render(&graph, &[]), "paths == 0 (NULL)\n");
    }
}
