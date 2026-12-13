# pathfinder

A command-line tool that finds **every** shortest path between **every** pair of islands connected by bridges. If several routes tie for the shortest distance, all of them are reported.

No third-party dependencies. Requires Rust 1.85 or newer (edition 2024).

## Usage

```bash
cargo run --release -- map.txt
```

The binary takes exactly one argument, the path to a map file.

### Input format

```text
<number of islands>
<island>-<island>,<distance>
...
```

- Island names consist of ASCII letters only and are case-sensitive.
- Distances are positive integers that fit in `u64`.
- Bridges are bidirectional. If a pair is listed more than once, the last distance wins.
- The island count in the header must equal the number of distinct names used.
- No blank lines, extra whitespace or CRLF line endings. One trailing newline is allowed.

### Example

`triangle.txt`:

```text
3
A-B,1
B-C,2
A-C,3
```

Output:

```text
========================================
Path: A -> B
Route: A -> B
Distance: 1
========================================
========================================
Path: A -> C
Route: A -> B -> C
Distance: 1 + 2 = 3
========================================
========================================
Path: A -> C
Route: A -> C
Distance: 3
========================================
========================================
Path: B -> C
Route: B -> C
Distance: 2
========================================
```

Islands are ordered by first appearance in the file. Each unordered pair is reported once; results are sorted by start island, then end island, then route. Unconnected pairs are omitted. If there are no paths at all, the program prints `paths == 0 (NULL)`.

### Errors

Errors go to stderr with exit code `1`.

| Message | Cause |
|---|---|
| `usage: ./pathfinder [filename]` | Wrong number of arguments |
| `error: file <name> does not exist` | The file could not be read (for any reason) |
| `error: file <name> is empty` | Zero-length file |
| `error: line <n> is not valid` | Malformed header or bridge line (1-based) |
| `error: invalid number of islands` | Header does not match the distinct names |

## Algorithm

**Dijkstra's algorithm from every source, keeping all shortest-path predecessors.**

1. **Search.** For each source island, run Dijkstra with a binary heap over an adjacency matrix. Textbook Dijkstra keeps one predecessor per node; here each node keeps a list. A strictly shorter distance resets the list, an equal one appends to it. The result is the shortest-path DAG rooted at the source.
2. **Enumeration.** For each destination with a greater index, a depth-first walk backwards through the DAG yields every shortest route. Positive weights guarantee the graph of predecessors is acyclic, so the walk terminates.
3. **Ordering.** Routes are sorted to make the output deterministic.

### Why not Floyd–Warshall?

Floyd–Warshall is a reasonable choice for all-pairs distances on a dense graph, at O(V³). Repeated Dijkstra has independent work per source, so it parallelizes without synchronizing on a shared matrix, and it benefits from sparse maps: far fewer heap operations when there are few bridges.

### Complexity

With `V` islands and `E` bridges:

| Stage | Cost |
|---|---|
| Search, all sources | O(V³ + V·E·log V) time |
| Graph storage | O(V²) memory |
| Enumeration and output | Proportional to the total length of all shortest routes (plus sorting) |

The O(V³) term comes from scanning a full matrix row for each visited node. An adjacency list would remove it and is the first change to make if maps become large and sparse.

The number of tied shortest routes can grow **exponentially** with `V` (a chain of diamonds doubles it at every step). No algorithm can list them all any faster, and all results are held in memory before printing.

### Concurrency

Sources are distributed across scoped threads, one per available core. Each worker claims the next source from an atomic counter, which balances uneven workloads. The threads share only the read-only matrix and that counter. Results are reassembled in source order, so output is identical for any thread count.

On small maps the thread startup cost likely outweighs the gain.

### Limits

Routes whose total distance does not fit in `u64` are skipped rather than wrapped around. A total of exactly `u64::MAX` is treated as unreachable.

## Project layout

| File | Responsibility |
|---|---|
| `src/main.rs` | Argument handling, file I/O, exit codes |
| `src/input.rs` | Parsing and validation |
| `src/paths.rs` | Shortest-path search and parallelism |
| `src/output.rs` | Report formatting |
| `tests/cli.rs` | End-to-end tests of the binary |

## Development

```bash
cargo test
```

```bash
cargo clippy --all-targets -- -D warnings
```

```bash
cargo fmt --check
```
