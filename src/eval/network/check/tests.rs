use super::super::tests::dense;
use super::super::{Network, WIDTH};
use super::*;

fn evaluator() -> Evaluator {
    let mut evaluator = Evaluator::default();
    let network = Network::read(&dense(WIDTH)).expect("a network");
    evaluator.set_network(Some(network));
    evaluator
}

/// The check passes on an exact network and says what it proved. It fails on
/// a refresh with one neuron one off, without a network, and where the trees
/// are too shallow to prove anything.
#[test]
fn the_check_passes_an_exact_network_and_nothing_else() {
    let checked = evaluator().check_network(1).expect("an exact network");
    let perspectives = [
        checked.moves,
        checked.captures,
        checked.castlings,
        checked.refreshed,
        checked.from_biases,
    ];
    assert_eq!(perspectives.iter().sum::<u64>(), 2 * checked.positions);

    let mut damaged = evaluator();
    let root = Board::from_fen(ROOTS[0]).expect("a valid root");
    let thread = damaged.network.as_mut().expect("a network");
    thread.damage(&root);
    let failure = damaged.check_network(1).expect_err("a damaged network");
    assert!(
        matches!(failure, CheckFailure::Differs { what: "sums", .. }),
        "{failure:?}"
    );

    let unproved = CheckFailure::Unreached(Checked::default());
    assert_eq!(evaluator().check_network(0), Err(unproved));
    let without = Evaluator::default().check_network(1);
    assert_eq!(without, Err(CheckFailure::NoNetwork));
}
