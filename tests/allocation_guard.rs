//! Per-node search code never allocates.
//!
//! A counting global allocator watches whole searches of the same positions
//! at two depths, at Threads 1 and 4. Search setup and each iteration may
//! allocate a little: the root node's move lists, the reported line. Nothing
//! per node may, so going deeper may add only a small fixed number of
//! allocations per extra iteration while the node count grows by more than an
//! order of magnitude. An allocation at every node, or at one node in a
//! hundred, breaks that bound.
//!
//! This file holds a single test on purpose: the counter is process-wide, so a
//! second test running in parallel would count into the same window.

use rarog::Searcher;
use rarog::board::Board;
use rarog::eval::network::WIDTH;
use rarog::search::SearchEvent;
use rarog::search::options::SearchOptions;
use rarog::tools::bench::BENCH_FENS;

#[path = "common/counting.rs"]
mod counting;
#[path = "common/network.rs"]
mod network;

use counting::{CountingAllocator, allocations};

#[global_allocator]
static GLOBAL: CountingAllocator = CountingAllocator;

/// The two searches' depths; each ply between them is one more iteration.
struct Depths {
    shallow: u32,
    deep: u32,
}

/// The search's trees are small: bench position 0 grows from 4,811 nodes at
/// depth 5 only 8.7-fold by depth 13 and 18.8-fold by 14, so it searches to
/// 15 in both builds, where it grows 28.6-fold.
const CLASSICAL: Depths = Depths {
    shallow: 5,
    deep: 15,
};
/// A network of random weights orders nothing, and its trees grow fast.
const NETWORK: Depths = Depths {
    shallow: 3,
    deep: 9,
};

/// Allocations one iteration may add, per searching thread: the line it
/// reports. Bench position 0 at one thread adds one allocation over eight
/// iterations. The bound is loose on purpose and still catches anything that
/// allocates at more than about one node in a hundred.
const ALLOCATIONS_PER_ITERATION_PER_THREAD: u64 = 64;

/// The deep search must be much larger than the shallow one, or a per-node
/// allocation could hide inside the budget.
const MIN_NODE_GROWTH: u64 = 10;

/// Bench positions of different kinds. Each must keep growing between the two
/// depths on every search this crate builds; a position the search solves
/// early (a forced mate) stops growing and cannot expose a per-node allocation.
const POSITIONS: [usize; 4] = [0, 12, 25, 33];

/// Allocations and nodes of one search from a cleared state, so the hash table
/// of an earlier search cannot shrink the tree. The board is built and the
/// state cleared before the window opens.
fn measured_search(searcher: &mut Searcher, options: &SearchOptions, depth: u32) -> (u64, u64) {
    let mut options = options.clone();
    options.limits.depth = Some(depth);
    let root = options.board.clone();
    searcher.new_game();
    let before = allocations();
    let result = searcher.search(root, &options, false, || SearchEvent::None);
    let allocations = allocations() - before;
    (allocations, result.nodes)
}

/// Positions in check at the rule-50 boundary, and whether the search scores
/// each as a draw. Only there does the search's draw test ask whether the side
/// to move is mated, a per-node path too rare for the growth bound to see.
const RULE50_BOUNDARY: [(&str, bool); 2] = [
    // Checked, with an escape: drawn.
    ("R3k3/8/8/8/8/8/8/4K3 b - - 100 120", true),
    // Mated by the move that reached the boundary: the mate stands.
    ("R3k3/8/4K3/8/8/8/8/8 b - - 100 120", false),
];

#[test]
fn allocations_grow_per_iteration_never_per_node() {
    for (fen, drawn) in RULE50_BOUNDARY {
        let board = Board::from_fen(fen).expect("FEN parses");
        assert!(
            board.halfmove_clock() >= 100 && board.is_in_check(),
            "{fen} must be in check at the boundary to reach the mate test"
        );
        let before = allocations();
        let result = board.is_draw(1);
        let allocations = allocations() - before;
        assert_eq!(result, drawn, "{fen}");
        assert_eq!(allocations, 0, "the rule-50 draw test allocated at {fen}");
    }

    let fixture = network::fixtures().swap_remove(0);
    let name = format!("rarog-allocation-guard-{}.net", std::process::id());
    let path = std::env::temp_dir().join(name);
    std::fs::write(&path, network::widened(&fixture.file, WIDTH)).expect(&fixture.name);
    let with_network = path.to_str().expect("a UTF-8 path");
    let classical = POSITIONS.map(|index| (index, "", CLASSICAL));
    let searches = classical
        .into_iter()
        .chain([(POSITIONS[1], with_network, NETWORK)]);

    for (index, eval_file, depths) in searches {
        // The single-thread shallow tree is the honest size of a depth-5
        // search of this position. The threaded searches are sized against it
        // below, because a threaded node count is the scheduler's as much as
        // the search's: on an oversubscribed host (CI's three-core macOS
        // runner at Threads 4) the main thread is starved while the helpers
        // run free, and a depth-5 search was once counted at 219,395 nodes.
        let mut single_thread_shallow_nodes = 0;
        for threads in [1, 4] {
            let fen = BENCH_FENS[index];
            let mut options = SearchOptions {
                board: Board::from_fen(fen).expect("bench FEN parses"),
                ..SearchOptions::default()
            };
            options.engine.threads = threads;
            options.engine.eval_file = eval_file.to_string();

            let mut searcher = Searcher::default();
            searcher.configure(&options.engine, rarog::search::options::HashRequest::Sent);
            // The first search pays one-time set-up (lazy tables, the helper
            // pool's first jobs); it is not what this test is about.
            measured_search(&mut searcher, &options, depths.shallow);

            let Depths { shallow, deep } = depths;
            let (shallow_allocations, shallow_nodes) =
                measured_search(&mut searcher, &options, shallow);
            let (deep_allocations, deep_nodes) = measured_search(&mut searcher, &options, deep);
            let context = format!(
                "Threads {threads}, bench position {index}, network {eval_file:?}: depth \
                 {shallow} made \
                 {shallow_allocations} allocations in {shallow_nodes} nodes, depth \
                 {deep} made {deep_allocations} in {deep_nodes}"
            );
            if threads == 1 {
                single_thread_shallow_nodes = shallow_nodes;
            }
            assert!(
                deep_nodes >= MIN_NODE_GROWTH * single_thread_shallow_nodes,
                "the deep search is too small to expose a per-node allocation; {context}"
            );
            let extra_iterations = u64::from(deep - shallow);
            let budget = ALLOCATIONS_PER_ITERATION_PER_THREAD
                * extra_iterations
                * u64::try_from(threads).expect("a thread count fits in u64");
            assert!(
                deep_allocations.saturating_sub(shallow_allocations) <= budget,
                "allocations grew faster than {ALLOCATIONS_PER_ITERATION_PER_THREAD} per \
                 iteration per thread (budget {budget}): per-node code allocates; {context}"
            );
        }
    }
    let _ = std::fs::remove_file(&path);
}
