use std::collections::HashMap;
use std::fmt;

/// Island graph. `weights[i][j]` is the distance between islands `i` and `j`, if there is a bridge.
#[derive(Debug)]
pub struct Graph {
    pub islands: Vec<String>,
    pub weights: Vec<Vec<Option<u64>>>,
}

#[derive(Debug, PartialEq, Eq)]
pub enum InputError {
    /// Line numbers start at 1.
    LineNotValid(usize),
    InvalidIslandCount,
}

impl fmt::Display for InputError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            InputError::LineNotValid(n) => write!(f, "error: line {n} is not valid"),
            InputError::InvalidIslandCount => write!(f, "error: invalid number of islands"),
        }
    }
}

/// Parses file contents in the format:
///
/// ```text
/// <number of islands>
/// Island1-Island2,distance
/// ...
/// ```
pub fn parse(text: &str) -> Result<Graph, InputError> {
    let text = text.strip_suffix('\n').unwrap_or(text);
    let mut lines = text.split('\n');

    let header = lines.next().unwrap_or("");
    if header.is_empty() || !header.bytes().all(|b| b.is_ascii_digit()) {
        return Err(InputError::LineNotValid(1));
    }
    let expected: usize = header.parse().map_err(|_| InputError::LineNotValid(1))?;

    let mut islands: Vec<String> = Vec::new();
    let mut index: HashMap<&str, usize> = HashMap::new();
    let mut edges: Vec<(usize, usize, u64)> = Vec::new();

    for (offset, line) in lines.enumerate() {
        let line_no = offset + 2;
        let (a, b, w) = parse_edge(line).ok_or(InputError::LineNotValid(line_no))?;

        let ia = intern(a, &mut islands, &mut index);
        let ib = intern(b, &mut islands, &mut index);
        edges.push((ia, ib, w));
    }

    if islands.len() != expected {
        return Err(InputError::InvalidIslandCount);
    }

    let n = islands.len();
    let mut weights = vec![vec![None; n]; n];
    for (a, b, w) in edges {
        weights[a][b] = Some(w);
        weights[b][a] = Some(w);
    }

    Ok(Graph { islands, weights })
}

/// Returns the island index, adding the island to the list if it is not known yet.
fn intern<'a>(
    name: &'a str,
    islands: &mut Vec<String>,
    index: &mut HashMap<&'a str, usize>,
) -> usize {
    if let Some(&id) = index.get(name) {
        return id;
    }
    let id = islands.len();
    islands.push(name.to_string());
    index.insert(name, id);
    id
}

/// Validates the `A-B,N` format: names are Latin letters only, distance is a positive integer.
fn parse_edge(line: &str) -> Option<(&str, &str, u64)> {
    let (ends, dist) = line.split_once(',')?;
    let (a, b) = ends.split_once('-')?;
    if !is_name(a) || !is_name(b) {
        return None;
    }
    if dist.is_empty() || !dist.bytes().all(|c| c.is_ascii_digit()) {
        return None;
    }
    let w: u64 = dist.parse().ok()?;
    if w == 0 {
        return None;
    }
    Some((a, b, w))
}

fn is_name(s: &str) -> bool {
    !s.is_empty() && s.bytes().all(|c| c.is_ascii_alphabetic())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_valid_graph() {
        let g = parse("3\nA-B,2\nB-C,4\n").unwrap();
        assert_eq!(g.islands, vec!["A", "B", "C"]);
        assert_eq!(g.weights[0][1], Some(2));
        assert_eq!(g.weights[1][0], Some(2));
        assert_eq!(g.weights[0][2], None);
    }

    #[test]
    fn rejects_bad_edge_line_with_number() {
        assert_eq!(
            parse("2\nA-B,2\nB-C-D,3\n").unwrap_err(),
            InputError::LineNotValid(3)
        );
    }

    #[test]
    fn rejects_non_digit_header() {
        assert_eq!(
            parse("x\nA-B,2\n").unwrap_err(),
            InputError::LineNotValid(1)
        );
    }

    #[test]
    fn rejects_wrong_island_count() {
        assert_eq!(
            parse("3\nA-B,2\n").unwrap_err(),
            InputError::InvalidIslandCount
        );
    }

    #[test]
    fn rejects_zero_distance_and_empty_lines() {
        assert_eq!(
            parse("2\nA-B,0\n").unwrap_err(),
            InputError::LineNotValid(2)
        );
        assert_eq!(
            parse("2\nA-B,1\n\nB-C,1\n").unwrap_err(),
            InputError::LineNotValid(3)
        );
    }

    #[test]
    fn rejects_empty_input_and_header() {
        assert_eq!(parse("").unwrap_err(), InputError::LineNotValid(1));
        assert_eq!(parse("\nA-B,1\n").unwrap_err(), InputError::LineNotValid(1));
    }

    #[test]
    fn rejects_header_that_overflows() {
        assert_eq!(
            parse("99999999999999999999999\n").unwrap_err(),
            InputError::LineNotValid(1)
        );
    }

    #[test]
    fn rejects_every_kind_of_malformed_edge() {
        let bad = [
            "A-B",                         // no comma
            "AB,1",                        // no hyphen
            "-B,1",                        // empty first name
            "A-,1",                        // empty second name
            "A1-B,1",                      // digit in name
            "A-B2,1",                      // digit in second name
            "A-B,",                        // no distance
            "A-B,-1",                      // negative distance
            "A-B,1\r",                     // CRLF
            "A-B,99999999999999999999999", // overflow
        ];
        for line in bad {
            assert_eq!(
                parse(&format!("2\n{line}\n")).unwrap_err(),
                InputError::LineNotValid(2),
                "{line:?}"
            );
        }
    }

    #[test]
    fn accepts_missing_newline_and_keeps_last_duplicate() {
        let g = parse("2\nA-B,2\nB-A,7").unwrap();
        assert_eq!(g.weights[0][1], Some(7));
        assert_eq!(g.weights[1][0], Some(7));
    }

    #[test]
    fn formats_errors() {
        assert_eq!(
            InputError::LineNotValid(4).to_string(),
            "error: line 4 is not valid"
        );
        assert_eq!(
            InputError::InvalidIslandCount.to_string(),
            "error: invalid number of islands"
        );
    }
}
