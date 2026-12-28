use super::*;
use crate::eval::Comparison;
use crate::eval::network::{WIDTH, fixtures::fixtures, fixtures::widened};
use std::path::PathBuf;
use std::sync::atomic::AtomicU64;

const MIDDLEGAME: &str = "r1bq1rk1/pppn1pbp/3p1np1/8/3BP3/2N2N2/PPPQ1PPP/2KR1B1R w - - 1 2";
const ENDGAME: &str = "8/2p5/3p4/KP5r/1R3p1k/8/4P1P1/8 w - - 0 1";

/// A file for one test, removed after it.
struct TestFile(PathBuf);

impl TestFile {
    fn new(name: &str, contents: &[u8]) -> Self {
        let name = format!("rarog-network-{}-{name}", std::process::id());
        let path = std::env::temp_dir().join(name);
        std::fs::write(&path, contents).unwrap();
        Self(path)
    }

    fn path(&self) -> String {
        self.0.to_str().unwrap().to_string()
    }
}

impl Drop for TestFile {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.0);
    }
}

/// Files of two networks at this build's width, which give `MIDDLEGAME` two
/// values, neither the one a new engine gives.
fn two_networks() -> [Vec<u8>; 2] {
    let board = Board::from_fen(MIDDLEGAME).unwrap();
    let mut seen = vec![values(&mut Searcher::default())[0]];
    let mut files = Vec::new();
    for fixture in fixtures() {
        let file = widened(&fixture.file, WIDTH);
        let value = network::Network::<WIDTH>::read(&file)
            .unwrap()
            .evaluate(&board);
        if !seen.contains(&value) {
            seen.push(value);
            files.push(file);
        }
    }
    files.truncate(2);
    files.try_into().expect("two such networks")
}

fn network_file(name: &str) -> TestFile {
    let [file, _] = two_networks();
    TestFile::new(name, &file)
}

fn options() -> EngineOptions {
    EngineOptions {
        hash_mb: 1,
        ..EngineOptions::default()
    }
}

fn searcher(engine: &EngineOptions) -> Searcher {
    let mut searcher = Searcher::default();
    searcher.configure(engine, HashRequest::Sent);
    searcher
}

/// What each thread's evaluator gives, the main thread's first.
fn values(searcher: &mut Searcher) -> Vec<i32> {
    let board = Board::from_fen(MIDDLEGAME).unwrap();
    let mut values = vec![searcher.main.evaluator.evaluate(&board)];
    searcher
        .pool
        .for_each_state(|state| values.push(state.worker.evaluator.evaluate(&board)));
    values
}

/// The search's nodes, best move and score.
fn search(searcher: &mut Searcher, engine: &EngineOptions, fen: &str) -> (u64, String, i32) {
    let mut options = SearchOptions {
        board: Board::from_fen(fen).unwrap(),
        engine: engine.clone(),
        ..SearchOptions::default()
    };
    options.limits.depth = Some(6);
    let result = searcher.search(options.board.clone(), &options, false, || SearchEvent::None);
    (result.nodes, result.bestmove.to_string(), result.score)
}

/// Before and after a change of `Threads`, and back with an empty path.
#[test]
fn a_loaded_network_reaches_every_thread_whenever_it_is_made() {
    let start = values(&mut searcher(&options()))[0];
    let board = Board::from_fen(MIDDLEGAME).unwrap();
    let file = network_file("threads");
    let expected = network::load(&file.path()).unwrap().evaluate(&board);
    assert_ne!(expected, start);

    let mut engine = options();
    let mut searcher = searcher(&engine);
    engine.eval_file = file.path();
    searcher.configure(&engine, HashRequest::NotSent);
    assert_eq!(values(&mut searcher), [expected]);
    engine.threads = 4;
    searcher.configure(&engine, HashRequest::NotSent);
    assert_eq!(values(&mut searcher), [expected; 4]);

    engine.eval_file.clear();
    searcher.configure(&engine, HashRequest::NotSent);
    assert_eq!(values(&mut searcher), [start; 4]);
    engine.eval_file = file.path();
    searcher.configure(&engine, HashRequest::NotSent);
    assert_eq!(values(&mut searcher), [expected; 4]);
}

/// After a load, and after going back, a used engine searches the tree of a
/// new one: nothing the old evaluation taught it is left.
#[test]
fn a_change_of_network_is_a_new_game() {
    let file = network_file("new-game");
    let without = options();
    let with = EngineOptions {
        eval_file: file.path(),
        ..options()
    };
    let new = [&without, &with].map(|engine| search(&mut searcher(engine), engine, MIDDLEGAME));
    assert_ne!(new[0], new[1]);

    let mut used = searcher(&without);
    for (engine, expected) in [(&with, &new[1]), (&without, &new[0])] {
        search(&mut used, engine, ENDGAME);
        search(&mut used, engine, MIDDLEGAME);
        assert!(used.hashfull() > 0);
        used.configure(engine, HashRequest::NotSent);
        assert_eq!(used.hashfull(), 0);
        assert_eq!(&search(&mut used, engine, MIDDLEGAME), expected);
    }
}

/// In whole searches every thread's evaluations, made from the sums it keeps,
/// are the network's own from nothing.
#[test]
fn every_evaluation_of_a_search_is_the_one_from_nothing() {
    let file = network_file("searches");
    for threads in [1, 4] {
        let engine = EngineOptions {
            eval_file: file.path(),
            threads,
            ..options()
        };
        let mut searcher = searcher(&engine);
        let mut comparisons = vec![Arc::new(Comparison::default())];
        searcher.main.evaluator.comparison = Some(Arc::clone(&comparisons[0]));
        searcher.pool.for_each_state(|state| {
            let comparison = Arc::new(Comparison::default());
            state.worker.evaluator.comparison = Some(Arc::clone(&comparison));
            comparisons.push(comparison);
        });
        assert_eq!(comparisons.len(), threads);
        let read = |count: &AtomicU64| count.load(Ordering::Relaxed);
        // On a busy machine a helper may hardly start before a search ends.
        let every_thread_searched = || {
            comparisons
                .iter()
                .all(|comparison| read(&comparison.compared) > 100)
        };
        for search_again in 1.. {
            for fen in [MIDDLEGAME, ENDGAME] {
                search(&mut searcher, &engine, fen);
            }
            searcher.new_game();
            if every_thread_searched() {
                break;
            }
            assert!(search_again < 100, "a helper never searched");
        }
        for (thread, comparison) in comparisons.iter().enumerate() {
            assert_eq!(read(&comparison.differed), 0, "thread {thread}");
        }
    }
}

/// The network, the table and what the threads learned stay as they were.
#[test]
fn a_file_that_gives_no_network_changes_nothing() {
    let file = network_file("kept");
    let damaged = TestFile::new("damaged", b"RAROGNET");
    let mut engine = options();
    engine.eval_file = file.path();
    let mut searcher = searcher(&engine);
    search(&mut searcher, &engine, MIDDLEGAME);
    let before = (values(&mut searcher), searcher.hashfull());
    assert!(before.1 > 0);
    for path in [damaged.path(), format!("{}-absent", damaged.path())] {
        engine.eval_file = path;
        searcher.configure(&engine, HashRequest::NotSent);
        assert_eq!((values(&mut searcher), searcher.hashfull()), before);
    }
}

/// The same path sent again is read again.
#[test]
fn a_file_written_again_is_loaded_again() {
    let [before, after] = two_networks();
    let file = TestFile::new("again", &before);
    let mut engine = options();
    engine.eval_file = file.path();
    let mut searcher = searcher(&engine);
    let first = values(&mut searcher);
    std::fs::write(&file.0, after).unwrap();
    searcher.configure(&engine, HashRequest::NotSent);
    assert_eq!(values(&mut searcher), first);
    searcher.configure_with(
        &engine,
        HashRequest::NotSent,
        SyzygyPathRequest::NotSent,
        EvalFileRequest::Sent,
    );
    assert_ne!(values(&mut searcher), first);
}

/// A new engine plays the network inside its build, or without one the
/// classical evaluation.
#[test]
fn a_new_engine_plays_what_its_build_holds() {
    let board = Board::from_fen(MIDDLEGAME).unwrap();
    let expected = match network::embedded() {
        Some(network) => network.evaluate(&board),
        None => crate::eval::classical::ClassicalEvaluator::default().evaluate(&board),
    };
    let mut engine = options();
    engine.threads = 2;
    assert_eq!(values(&mut searcher(&engine)), [expected; 2]);
}
