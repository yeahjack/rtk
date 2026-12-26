mod common;
use std::fs;

#[test]
fn late_fixed_match_keeps_number_and_recall() {
    let dir = common::tempdir();
    let line = format!("{}NEEDLE中NEEDLE{}\n", "甲".repeat(8000), "乙".repeat(1500));
    fs::write(dir.path().join("line.txt"), &line).unwrap();
    let run = |args: &[&str]| {
        let out = common::rtk_command()
            .current_dir(dir.path())
            .args(args)
            .output()
            .unwrap();
        assert!(out.status.success(), "{:?}", out.stderr);
        String::from_utf8(out.stdout).unwrap()
    };
    let shown = run(&["grep", "-nF", "NEEDLE", "line.txt"]);
    assert!(shown.starts_with("1:"));
    assert!(shown.contains("NEEDLE中NEEDLE"));
    assert!(shown.chars().count() < 2200);
    let id = shown
        .split_once("rtk recall ")
        .unwrap()
        .1
        .split(']')
        .next()
        .unwrap();
    assert_eq!(run(&["recall", id]), format!("1:{line}"));
}
