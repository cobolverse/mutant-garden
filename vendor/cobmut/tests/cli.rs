//! The mutants cobmut makes of the examples, without running any compiler.

use std::process::Command;

fn list(args: &[&str]) -> String {
    let out = Command::new(env!("CARGO_BIN_EXE_cobmut")).args(args).output().unwrap();
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    String::from_utf8(out.stdout).unwrap()
}

fn count(listing: &str, op: &str) -> usize {
    listing
        .lines()
        .filter(|l| l.starts_with('#') && l.split_whitespace().nth(2) == Some(op))
        .count()
}

#[test]
fn every_operator_fires_on_bank() {
    let l = list(&["--list", "examples/bank.cut"]);
    for op in ["ror", "lcr", "neg", "aor", "verb", "move", "const", "del"] {
        assert!(count(&l, op) > 0, "no {op} mutants:\n{l}");
    }
}

#[test]
fn word_relations_become_symbols_in_place() {
    let l = list(&["--list", "examples/bank.cut"]);
    assert!(l.contains("+            IF WS-AMOUNT IS > 500\n"), "{l}");
    assert!(l.contains("+            IF WS-AMOUNT IS < 500\n"), "{l}");
    // NOT > is <=: its boundary is <, its negation >
    assert!(l.contains("`NOT >` to `<`") && l.contains("`NOT >` to `>`"), "{l}");
}

#[test]
fn verb_swaps_rename_the_scope_terminator() {
    let l = list(&["--list", "examples/bank.cut", "--ops", "verb"]);
    assert!(
        l.contains("+                SUBTRACT WS-AMOUNT FROM ACCT-BALANCE\n"),
        "{l}"
    );
    assert!(l.contains("+                END-SUBTRACT\n"), "{l}");
    assert!(l.contains("+            DIVIDE 1 INTO WS-INTEREST.\n"), "{l}");
}

#[test]
fn compute_assignment_is_not_a_relation() {
    let l = list(&["--list", "examples/bank.cut", "--ops", "ror"]);
    assert!(!l.contains("COMPUTE"), "{l}");
}

#[test]
fn copybooks_are_not_mutated_and_divisors_never_become_zero() {
    let l = list(&["--list", "examples/bank.cut"]);
    assert!(!l.contains("ACCOUNT.cpy"));
    assert!(!l.contains("BY 0 "), "{l}");
}

#[test]
fn deleting_a_multi_line_statement_leaves_one_continue() {
    let l = list(&["--list", "examples/bank.cut", "--ops", "del", "--lines", "52"]);
    assert_eq!(l.matches("\n       +").count(), 1, "{l}");
    assert!(l.contains("+            CONTINUE"), "{l}");
}

#[test]
fn free_format_works() {
    let l = list(&["--list", "examples/grades.cut"]);
    assert!(l.contains("+         WHEN WS-SCORE > 90 MOVE \"A\" TO WS-GRADE"), "{l}");
    // subscripts are left alone: WS-ENTRY(WS-I) never becomes WS-ENTRY(WS-I + 1)
    assert!(!l.contains("WS-ENTRY(2"), "{l}");
}

#[test]
fn zero_moves_pick_a_value_that_fits() {
    let l = list(&["--list", "examples/grades.cut", "--ops", "move"]);
    assert!(l.contains("`MOVE 0 TO` to `MOVE 1 TO`"), "{l}");
    let l = list(&["--list", "examples/bank.cut", "--ops", "move"]);
    assert!(!l.contains("SPACE TO WS-RATE"), "{l}");
}

#[test]
fn ops_and_lines_filter() {
    let l = list(&["--list", "examples/bank.cut", "--ops", "lcr"]);
    assert_eq!(count(&l, "lcr"), l.lines().filter(|x| x.starts_with('#')).count());
    let l = list(&["--list", "examples/bank.cut", "--lines", "30-30"]);
    assert!(
        l.lines()
            .filter(|x| x.starts_with('#'))
            .all(|x| x.contains("bank.cbl:30:")),
        "{l}"
    );
}

#[test]
fn emit_prints_a_whole_mutant() {
    let m = list(&["--emit", "1", "examples/bank.cut"]);
    let orig = std::fs::read_to_string("examples/bank.cbl").unwrap();
    assert_eq!(m.lines().count(), orig.lines().count());
    assert_ne!(m, orig);
}

#[test]
fn a_program_needs_no_suite_for_listing() {
    let l = list(&["--list", "--program", "examples/bank.cbl"]);
    assert!(l.starts_with("examples/bank.cbl: "), "{l}");
}
