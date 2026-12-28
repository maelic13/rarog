use std::path::{Path, PathBuf};

use serde_json::json;

use crate::{
    checkpoint::{CheckpointManifest, FLOAT_WEIGHTS, Progress},
    holdout::validate_run,
    network::{Architecture, Network},
    pack::packs_at,
    train::{RUN_MANIFEST, checkpoint_folder},
};

use super::*;

const START: &str = "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1";
const RESERVED: i16 = i16::MIN;

struct TestGame {
    split: u8,
    start: &'static str,
    /// 0 when Black won, 1 for a draw, 2 when White won.
    result: u8,
    /// Each move with the score printed for it, from White's side.
    plies: Vec<(&'static str, i16)>,
}

fn game(split: u8, start: &'static str, result: u8, plies: &[(&'static str, i16)]) -> TestGame {
    TestGame {
        split,
        start,
        result,
        plies: plies.to_vec(),
    }
}

/// A folder of this test's own, removed when the test ends.
struct Folder(PathBuf);

impl Folder {
    fn new(name: &str) -> Self {
        let path = std::env::temp_dir().join(format!("rarog-stream-{}-{name}", std::process::id()));
        std::fs::create_dir_all(&path).unwrap();
        Self(path)
    }
}

impl std::ops::Drop for Folder {
    fn drop(&mut self) {
        std::fs::remove_dir_all(&self.0).unwrap();
    }
}

fn constants() -> Constants {
    serde_json::from_value(json!({
        "printed_score": {
            "rule": "cp = 100 * x * 1024 / (HceScale * a(m)), rounded; a a cubic in m / anchor, from the cube down",
            "a": [-75.28305488, 256.14974318, -299.94090551, 272.73717513],
            "material": {"pawn": 1, "knight": 3, "bishop": 3, "rook": 5, "queen": 9},
            "material_range": [17, 78], "anchor": 58.0, "largest_ordinary_cp": 19760
        },
        "search_scaling": {
            "rule": "v += material * v / material_divisor; v -= v * rule50 / rule50_divisor",
            "hce_scale": 1024, "pawn": 521, "knight": 781, "bishop": 825, "rook": 1276, "queen": 2538,
            "material_divisor": 92840, "rule50_divisor": 189
        }
    }))
    .unwrap()
}

fn write_pack(folder: &Path, games: &[TestGame], label_rule: &str) -> PathBuf {
    let (mut pack, mut splits) = (Vec::new(), Vec::new());
    for game in games {
        let mut board = Board::new();
        board.set_from_fen(game.start).unwrap();
        let start = Game::new(&board);
        let bytes_before = pack.len();
        let mut packed = start;
        for &(uci, score) in &game.plies {
            let played = board.parse_uci(uci).unwrap();
            packed.add_move(played, score);
            assert!(board.make_move_simple(played));
        }
        packed.serialise_into(&mut pack).unwrap();
        pack[bytes_before + 30] = game.result;
        splits.push(game.split);
    }
    let path = folder.join("games.vf");
    std::fs::write(&path, &pack).unwrap();
    std::fs::write(folder.join("games.splits"), &splits).unwrap();
    let manifest = json!({
        "schema": "rarog-pack-v1",
        "pack": {"sha256": hex_digest(&pack).to_uppercase()},
        "splits": {"sha256": hex_digest(&splits), "codes": {"train": 0, "validation": 1, "test": 2}},
        "counts": {"games": games.len(), "plies": games.iter().map(|game| game.plies.len()).sum::<usize>()},
        "labels": {"rule": label_rule, "reserved": RESERVED},
        "engine": {"sha256": "AB"},
        "limits": {"hard_nodes": 8000},
        "constants": constants()
    });
    write_json(&folder.join("games.manifest.json"), &manifest).unwrap();
    path
}

const EXACT: &str = "exact: a ply at the cap is reserved";

/// The training rows of one recipe, in the packs' order, and their counts.
fn training_rows(name: &str, games: &[TestGame], recipe: &Recipe) -> (Vec<ChessBoard>, Counts) {
    let folder = Folder::new(name);
    let set = PackSet::open(&[write_pack(&folder.0, games, EXACT)]).unwrap();
    let rows = collect(&set, &set.games(Split::Train), recipe).unwrap();
    let counts = rows.counts();
    (rows.rows, counts)
}

fn dropped(counts: &Counts, name: &str) -> usize {
    counts.dropped[name]
}

/// A game with one ply for each rule, and plies that pass them all.
fn eventful_game() -> TestGame {
    game(
        0,
        START,
        2,
        &[
            ("e2e4", 100),
            ("d7d5", -100),
            ("e4d5", 40),       // a capture
            ("d8d5", 40),       // a capture
            ("b1c3", RESERVED), // no exact label
            ("d5e5", 19_760),   // the band's end
            ("f1e2", 10),       // in check
            ("e5a5", -32_760),  // a mate
            ("g1f3", -19_759),
            ("g8f6", 250),
        ],
    )
}

#[test]
fn the_skip_rule_drops_each_kind_and_the_rest_is_turned_to_the_side_to_move() {
    let promotion = game(
        0,
        "8/P6k/8/8/8/8/8/K7 w - - 7 60",
        0,
        &[("a7a8q", 300), ("h7h6", 400)],
    );
    let (rows, counts) = training_rows("skip", &[eventful_game(), promotion], &Recipe::default());
    let numbers = |name| dropped(&counts, name);
    assert_eq!(numbers("no_exact_label"), 1);
    assert_eq!(numbers("beyond_ordinary_scores"), 2);
    assert_eq!(numbers("in_check"), 1);
    assert_eq!(numbers("capture_or_promotion"), 3);
    assert_eq!((counts.games, counts.plies, counts.rows), (2, 12, 5));

    // 100 centipawns with every man on is 118: 1.4953 a centipawn, less the
    // search's 1.2686. White won the first game, Black the second.
    let labels: Vec<(i16, u8)> = rows.iter().map(|row| (row.score, row.result)).collect();
    assert_eq!(labels[..2], [(118, 2), (118, 0)]);
    assert_eq!(rows[2].result, 2);
    assert_eq!(labels[4].1, 2);
    assert_eq!(rows[4].extra[0], 0);
    assert_eq!(counts.results, [2, 0, 3]);
}

#[test]
fn a_recipe_drops_what_its_parameters_say() {
    let count = |recipe: Recipe, name: &str| {
        let (_, counts) = training_rows(&format!("recipe-{name}"), &[eventful_game()], &recipe);
        (dropped(&counts, name), counts.rows)
    };
    assert_eq!(
        count(
            Recipe {
                first_ply: 1,
                ..Recipe::default()
            },
            "before_first_ply"
        ),
        (1, 3)
    );
    assert_eq!(
        count(
            Recipe {
                max_cp: Some(100),
                ..Recipe::default()
            },
            "outside_score_band"
        ),
        (2, 2)
    );
    // The last capture is the fourth ply; four quiet plies stand before Nf3.
    let (rows, _) = training_rows("clocks", &[eventful_game()], &Recipe::default());
    let clocks: Vec<u8> = rows.iter().map(|row| row.extra[0]).collect();
    assert_eq!(clocks, [0, 0, 4, 5]);
    assert_eq!(
        count(
            Recipe {
                max_clock: Some(4),
                ..Recipe::default()
            },
            "clock_too_high"
        ),
        (1, 3)
    );
    let two = [eventful_game(), eventful_game()];
    let folder = Folder::new("games");
    write_corpus(&[write_pack(&folder.0, &two, EXACT)], &folder.0, false).unwrap();
    let recipe = Recipe {
        games: Some(1),
        ..Recipe::default()
    };
    let training = write_training_file(&folder.0, recipe, 1, &folder.0.join("one.rows")).unwrap();
    assert_eq!((training.counts.games, training.counts.rows), (1, 4));
}

#[test]
fn a_position_is_kept_once_in_a_game_and_counted_across_games() {
    // The start comes back after four plies, and again after eight; its first
    // label is not exact, so the second one is the row.
    let shuffle = ["g1f3", "g8f6", "f3g1", "f6g8"];
    let scores = [RESERVED, 20, 30, 40, 50, 60, 70, 80, 90];
    let moves = shuffle.iter().cycle().zip(scores);
    let plies: Vec<(&'static str, i16)> = moves.map(|(&uci, score)| (uci, score)).collect();
    let games = [game(0, START, 1, &plies), game(0, START, 1, &plies)];

    let (rows, counts) = training_rows("repeats", &games, &Recipe::default());
    assert_eq!(dropped(&counts, "repeat_in_game"), 8);
    assert_eq!((counts.rows, counts.unique_positions), (8, 4));
    // 20, 30 and 40 come first; 50 is the start's first exact label. Black is
    // to move in the first and the third.
    let cp = |cp: i16| target(cp, &[16, 4, 4, 4, 2], &constants()).unwrap();
    let scores: Vec<i16> = rows[..4].iter().map(|row| row.score).collect();
    assert_eq!(scores, [-cp(20), cp(30), -cp(40), cp(50)]);

    let folder = Folder::new("across");
    write_corpus(&[write_pack(&folder.0, &games, EXACT)], &folder.0, false).unwrap();
    let recipe = Recipe {
        drop_repeats: true,
        ..Recipe::default()
    };
    let counts = write_training_file(&folder.0, recipe, 1, &folder.0.join("once.rows"))
        .unwrap()
        .counts;
    assert_eq!(
        (counts.rows, dropped(&counts, "repeat_across_games")),
        (4, 4)
    );
}

#[test]
fn the_side_to_move_is_part_of_a_position() {
    let row = |fen: &str| {
        let mut board = Board::new();
        board.set_from_fen(fen).unwrap();
        identity(&labelled_row(&board, 1, 0).unwrap(), board.turn())
    };
    // The second is the first with the colours changed over: the same row.
    assert_ne!(
        row("4k3/8/8/8/8/8/P7/4K3 w - - 0 1"),
        row("4k3/p7/8/8/8/8/8/4K3 b - - 0 1")
    );
    // The clock and the castling rights are not part of it.
    assert_eq!(
        row("4k3/8/8/8/8/8/8/4K2R w K - 0 1"),
        row("4k3/8/8/8/8/8/8/4K2R w - - 9 30")
    );
}

#[test]
fn the_holdout_has_its_own_games_and_no_position_of_a_training_game() {
    // The training game's first position is reserved, its third is a capture's
    // and its last has no ply: none is a training row, all are its positions.
    let training = game(
        0,
        START,
        1,
        &[("e2e4", RESERVED), ("d7d5", 11), ("e4d5", 12), ("g8f6", 13)],
    );
    let validation = game(
        1,
        START,
        1,
        &[
            ("e2e4", 21),
            ("d7d5", 22),
            ("e4d5", 23),
            ("g8f6", 24),
            ("g1f3", 25),
            ("b8d7", 26),
        ],
    );
    let test = game(2, START, 1, &[("d2d4", 31), ("g8f6", 32), ("c2c4", 33)]);
    let folder = Folder::new("holdout");
    let corpus = write_corpus(
        &[write_pack(&folder.0, &[training, validation, test], EXACT)],
        &folder.0,
        false,
    )
    .unwrap();

    let cp = |cp: i16| target(cp, &[16, 4, 4, 4, 2], &constants()).unwrap();
    // The validation game leaves the training game's path with Nf3; a pawn is
    // off by then.
    let one_pawn_less = |cp: i16| target(cp, &[15, 4, 4, 4, 2], &constants()).unwrap();
    let scores = |rows: Vec<ChessBoard>| rows.iter().map(|row| row.score).collect::<Vec<_>>();
    assert_eq!(
        scores(corpus.validation_rows(&folder.0).unwrap()),
        [-one_pawn_less(26)]
    );
    assert_eq!(dropped(&corpus.validation_counts, "in_training"), 4);
    // The test game shares only the start with the training game.
    assert_eq!(
        scores(corpus.open_test_rows(&folder.0).unwrap()),
        [-cp(32), cp(33)]
    );
    assert!(
        corpus.open_test_rows(&folder.0).is_err(),
        "the test rows open once"
    );
    assert_eq!((corpus.training_games, corpus.training_positions), (1, 5));

    let training =
        write_training_file(&folder.0, Recipe::default(), 1, &folder.0.join("t.rows")).unwrap();
    let rows = TrainingFile::open(&folder.0.join("t.rows")).unwrap().1;
    assert_eq!((training.counts.games, scores(rows).len()), (1, 2));
    assert!(TrainingFile::open(&folder.0.join("validation.rows")).is_err());
    assert!(
        write_corpus(&[folder.0.join("games.vf")], &folder.0, false).is_err(),
        "a corpus is written once"
    );
}

/// The engine's own steps forward: the evaluator's value, the overall factor,
/// the material term, the printing. The target is the value it began with.
#[test]
fn a_target_undoes_the_search_and_the_printing_at_any_overall_factor() {
    let constants = constants();
    for men in [[16, 4, 4, 4, 2], [9, 1, 2, 3, 2], [4, 0, 1, 1, 0]] {
        let printed = &constants.printed_score;
        let m = f64::from(material(&men, &printed.material).clamp(17, 78)) / 58.0;
        let a = printed.a.iter().fold(0.0, |sum, c| sum * m + c);
        let growth = 1.0 + f64::from(material(&men, &constants.search_scaling.men)) / 92_840.0;
        for hce_scale in [1024.0, 900.0] {
            for value in [-1500.0, -37.0, 3.0, 420.0] {
                let searched = value * hce_scale / 1024.0 * growth;
                let cp = (100.0 * searched * 1024.0 / (hce_scale * a)).round();
                let back = f64::from(target(cp as i16, &men, &constants).unwrap());
                assert!(
                    (back - value).abs() <= 1.6,
                    "{men:?} {hce_scale} {value}: {back}"
                );
            }
        }
    }
    // By hand: material 6 counts as 17, a is 204.93, the search's growth
    // 1.01936, so -250 is -502.6. Halves go away from zero on both sides.
    assert_eq!(target(-250, &[1, 0, 0, 1, 0], &constants), Some(-503));
    assert_eq!(target(250, &[1, 0, 0, 1, 0], &constants), Some(503));
    assert_eq!(target(19_759, &[0, 0, 0, 0, 1], &constants), None);
}

#[test]
fn a_seed_fixes_the_order_and_nothing_else() {
    let folder = Folder::new("order");
    write_corpus(
        &[write_pack(
            &folder.0,
            &[eventful_game(), eventful_game()],
            EXACT,
        )],
        &folder.0,
        false,
    )
    .unwrap();
    let rows = |name: &str, seed: u64| {
        let path = folder.0.join(name);
        write_training_file(&folder.0, Recipe::default(), seed, &path).unwrap();
        std::fs::read(path).unwrap()
    };
    // The manifest's scales are fitted to the file's own rows.
    rows("scales.rows", 1);
    let (training, held) = TrainingFile::open(&folder.0.join("scales.rows")).unwrap();
    assert_eq!((training.scales.overall.rows, held.len()), (8, 8));
    let (first, again, other) = (rows("a.rows", 1), rows("b.rows", 1), rows("c.rows", 2));
    assert_eq!(first, again);
    assert_ne!(first, other);
    let sorted = |bytes: &[u8]| {
        let mut rows = bytes.as_chunks::<32>().0.to_vec();
        rows.sort_unstable();
        rows
    };
    assert_eq!(sorted(&first), sorted(&other));
}

#[test]
fn a_pack_is_held_to_its_manifest_and_its_labels_rule() {
    let folder = Folder::new("manifest");
    let printed = write_pack(&folder.0, &[eventful_game()], "as printed, exact or not");
    let one = std::slice::from_ref(&printed);
    assert!(write_corpus(one, &folder.0, false).is_err());
    assert!(!write_corpus(one, &folder.0, true).unwrap().labels_exact);
    assert!(PackSet::open(&[printed.clone(), printed.clone()]).is_err());
    let mut bytes = std::fs::read(&printed).unwrap();
    bytes[34] ^= 1;
    std::fs::write(&printed, bytes).unwrap();
    assert!(PackSet::open(&[printed]).is_err());
}

/// Puts scales into a corpus's manifest: its few rows cannot ask for any.
fn give_scales(folder: &Path, overall: f64, by_output: [f64; OUTPUTS]) {
    let path = folder.join(CORPUS_MANIFEST);
    let mut manifest: Value = read_json(&path).unwrap();
    manifest["scales"]["overall"]["scale"] = json!(overall);
    for (output, scale) in by_output.iter().enumerate() {
        manifest["scales"]["by_output"][output]["scale"] = json!(scale);
    }
    write_json(&path, &manifest).unwrap();
}

const OWN_SCALES: [f64; OUTPUTS] = [300.0, 160.0, 140.0, 130.0, 145.0, 150.0, 165.0, 180.0];

#[test]
fn own_output_scales_put_every_target_at_its_output_s_scale() {
    // The first game stays in output 7; the second has three men.
    let bare = game(
        0,
        "8/P6k/8/8/8/8/8/K7 w - - 0 60",
        1,
        &[("a1b1", 400), ("h7h6", -30_000)],
    );
    let folder = Folder::new("own-scales");
    let pack = write_pack(&folder.0, &[eventful_game(), bare], EXACT);
    write_corpus(&[pack], &folder.0, false).unwrap();
    let write = |name: &str, own_output_scales: bool| {
        let recipe = Recipe {
            own_output_scales,
            ..Recipe::default()
        };
        let training = write_training_file(&folder.0, recipe, 1, &folder.0.join(name))?;
        Ok::<_, String>((training, TrainingFile::open(&folder.0.join(name))?.1))
    };
    assert!(write("none.rows", true).is_err(), "outputs without a scale");

    give_scales(&folder.0, 149.6, OWN_SCALES);
    let (base, plain) = write("plain.rows", false).unwrap();
    let (own, scaled) = write("own.rows", true).unwrap();
    assert_eq!((base.unit_scale, base.target_scales), (Some(150), None));
    assert_eq!(
        (own.unit_scale, own.target_scales),
        (Some(150), Some(OWN_SCALES))
    );
    assert_eq!(base.counts, own.counts);
    let mut outputs = Vec::new();
    for (plain, scaled) in plain.iter().zip(&scaled) {
        let output = output_of(plain);
        let expected = (f64::from(plain.score) * 150.0 / OWN_SCALES[output]).round();
        assert_eq!(f64::from(scaled.score), expected);
        assert_eq!(
            ChessBoard { score: 0, ..*plain },
            ChessBoard {
                score: 0,
                ..*scaled
            }
        );
        outputs.push(output);
    }
    assert!(outputs.contains(&0) && outputs.contains(&7));
    assert_eq!(at_own_scale(-32_000, 150, 130.0), -i16::MAX);
}

#[test]
fn fewer_games_come_from_every_pack_and_nest() {
    let folder = Folder::new("nest");
    // The score tells a game: the first forty are one pack's, and so on.
    let games: Vec<TestGame> = (0..80)
        .map(|n| game(0, START, 1, &[("e2e4", 10 * n)]))
        .collect();
    write_corpus(&[write_pack(&folder.0, &games, EXACT)], &folder.0, false).unwrap();
    let scores = |games: usize| {
        let path = folder.0.join(format!("{games}.rows"));
        let recipe = Recipe {
            games: Some(games),
            ..Recipe::default()
        };
        write_training_file(&folder.0, recipe, 1, &path).unwrap();
        let rows = TrainingFile::open(&path).unwrap().1;
        rows.iter().map(|row| row.score).collect::<HashSet<i16>>()
    };
    let (ten, thirty) = (scores(10), scores(30));
    assert_eq!((ten.len(), thirty.len()), (10, 30));
    assert!(ten.is_subset(&thirty));
    let middle = target(400, &[16, 4, 4, 4, 2], &constants()).unwrap();
    let early = thirty.iter().filter(|&&score| score < middle).count();
    assert!(
        (8..=22).contains(&early),
        "{early} of 30 from the first half"
    );
}

#[test]
fn a_folder_gives_its_proved_packs_and_names_the_others() {
    let folder = Folder::new("folder");
    assert!(packs_at(&folder.0).is_err());
    let path = |name: &str| folder.0.join(name);
    for name in ["b.vf", "a.vf", "c.vf", "a.splits"] {
        std::fs::write(path(name), "").unwrap();
    }
    assert_eq!(
        packs_at(&folder.0).unwrap(),
        (vec![path("a.vf"), path("b.vf"), path("c.vf")], vec![])
    );
    std::fs::write(path("a.verified.json"), "").unwrap();
    std::fs::write(path("c.verified.json"), "").unwrap();
    assert_eq!(
        packs_at(&folder.0).unwrap(),
        (vec![path("a.vf"), path("c.vf")], vec![path("b.vf")])
    );
    assert_eq!(packs_at(&path("b.vf")).unwrap().0, [path("b.vf")]);
}

/// Three checkpoints whose every value is known.
#[test]
fn validation_reads_a_run_on_its_own_corpus_and_records_the_choice() {
    let folder = Folder::new("run");
    let games = [
        game(0, "4k3/8/8/8/8/8/P7/4K3 w - - 0 1", 1, &[("a2a3", 0)]),
        game(1, START, 2, &[("d2d4", 0), ("d7d5", 0), ("g1f3", 50)]),
    ];
    let corpus = folder.0.join("made/for/it");
    write_corpus(&[write_pack(&folder.0, &games, EXACT)], &corpus, false).unwrap();
    give_scales(&corpus, 150.0, OWN_SCALES);

    let run = folder.0.join("run");
    let mut checkpoints = Vec::new();
    for (superbatch, bias) in [(1, 0.1), (2, 0.4), (3, -0.3)] {
        let path = run.join(checkpoint_folder(superbatch));
        std::fs::create_dir_all(path.join("optimiser_state")).unwrap();
        let architecture = Architecture::new(4, 150).unwrap();
        let network = Network::with_output_biases(architecture, [bias; OUTPUTS]);
        std::fs::write(path.join(FLOAT_WEIGHTS), network.float_file().unwrap()).unwrap();
        let progress = Progress {
            superbatch,
            rows_seen: 10 * superbatch,
            passes: 1.0,
        };
        checkpoints.push(CheckpointManifest::write(&network, &path, progress).unwrap());
    }
    let manifest = |corpus_sha256: &str| json!({"kept": 7, "corpus_manifest_sha256": corpus_sha256, "checkpoints": checkpoints});
    let path = run.join(RUN_MANIFEST);
    write_json(&path, &manifest("another")).unwrap();
    assert!(validate_run(&run, &corpus).is_err());

    write_json(&path, &manifest(&Corpus::manifest_sha256(&corpus).unwrap())).unwrap();
    let validation = validate_run(&run, &corpus).unwrap();
    // Two winning rows for White and one lost for Black, all at the same
    // value: the middle checkpoint's 0.4 costs least.
    assert_eq!(validation.chosen, checkpoints[1].net);
    let recorded: Value = read_json(&path).unwrap();
    assert_eq!(recorded["validation"]["chosen"], json!(checkpoints[1].net));
    assert_eq!(
        recorded["validation"]["checkpoints"][2]["rows_seen"],
        json!(30)
    );
    assert_eq!(recorded["kept"], json!(7));
    assert!(
        !corpus.join(TEST_MARKER).exists(),
        "the test rows stay unread"
    );
}
