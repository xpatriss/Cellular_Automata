//! Testy uruchomienia aplikacji terminalowej.

use std::process::{Command, Output};

fn run(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_cellular-automata"))
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .args(args)
        .output()
        .expect("Oczekiwano uruchomienia aplikacji")
}

fn successful_output(args: &[&str]) -> String {
    let output = run(args);
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8(output.stdout).expect("Oczekiwano tekstu UTF-8")
}

#[test]
fn help_lists_the_required_options() {
    let text = successful_output(&["--help"]);
    for option in [
        "--rule",
        "--pattern",
        "--width",
        "--height",
        "--edge",
        "--steps",
        "--delay-ms",
    ] {
        assert!(text.contains(option), "Brak opcji {option} w pomocy");
    }
}

#[test]
fn life_centers_a_blinker_and_displays_each_generation() {
    let text = successful_output(&[
        "--rule",
        "life",
        "--pattern",
        "pliki wzorców/life_blinker.txt",
        "--width",
        "5",
        "--height",
        "5",
        "--steps",
        "1",
        "--delay-ms",
        "0",
    ]);
    assert_eq!(
        text,
        concat!(
            "Pokolenie 0\n.....\n.....\n.###.\n.....\n.....\n",
            "Pokolenie 1\n.....\n..#..\n..#..\n..#..\n.....\n",
        )
    );
}

#[test]
fn brain_runs_with_its_own_rule() {
    let text = successful_output(&[
        "--rule",
        "brain",
        "--pattern",
        "pliki wzorców/brain_block.txt",
        "--width",
        "4",
        "--height",
        "4",
        "--steps",
        "1",
        "--delay-ms",
        "0",
    ]);
    assert!(text.ends_with("Pokolenie 1\n.##.\n#oo#\n#oo#\n.##.\n"));
}

#[test]
fn ant_wraps_on_a_single_cell_grid() {
    let text = successful_output(&[
        "--rule",
        "ant",
        "--edge",
        "wrap",
        "--pattern",
        "pliki wzorców/ant_single.txt",
        "--width",
        "1",
        "--height",
        "1",
        "--steps",
        "1",
        "--delay-ms",
        "0",
    ]);
    assert_eq!(text, "Pokolenie 0\n^\nPokolenie 1\nd\n");
}

#[test]
fn starts_without_a_pattern() {
    for (rule, symbols) in [("life", ".#"), ("brain", ".#o"), ("ant", ".#^w")] {
        let text = successful_output(&[
            "--rule", rule, "--width", "4", "--height", "3", "--steps", "0",
        ]);
        let mut lines = text.lines();
        assert_eq!(lines.next(), Some("Pokolenie 0"));
        let rows: Vec<&str> = lines.collect();
        assert_eq!(rows.len(), 3);
        assert!(rows.iter().all(|row| row.chars().count() == 4));
        assert!(
            rows.iter()
                .flat_map(|row| row.chars())
                .all(|cell| symbols.contains(cell))
        );
        if rule == "ant" {
            let ants = rows
                .iter()
                .flat_map(|row| row.chars())
                .filter(|cell| matches!(cell, '^' | 'w'));
            assert_eq!(ants.count(), 1);
        }
    }
}

#[test]
fn rejects_invalid_arguments() {
    for (args, expected) in [
        (["--width", "0"], "muszą być dodatnie"),
        (["--width", "abc"], "wymaga nieujemnej liczby"),
        (["--rule", "other"], "Reguła musi"),
        (["--edge", "other"], "Tryb krawędzi musi"),
    ] {
        let output = run(&args);
        assert!(!output.status.success());
        assert!(String::from_utf8_lossy(&output.stderr).contains(expected));
    }
}

#[test]
fn reports_a_missing_pattern_and_exits_with_an_error() {
    let output = run(&[
        "--pattern",
        "pliki wzorców/missing_pattern_for_test.txt",
        "--steps",
        "0",
    ]);
    assert!(!output.status.success());
    assert!(output.stdout.is_empty());
    assert!(String::from_utf8_lossy(&output.stderr).contains("Błąd wejścia lub wyjścia"));
}
