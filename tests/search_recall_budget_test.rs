#![cfg(unix)]

mod common;

#[test]
fn busy_files_share_recall_space_with_later_files() {
    let dir = tempfile::tempdir().expect("tempdir");
    let root = dir.path();
    std::fs::create_dir(root.join("corpus")).unwrap();
    let rtk = || {
        let mut command = common::rtk_command();
        command
            .current_dir(root)
            .env("RTK_RECALL_DB", root.join("recall.db"));
        command
    };
    // Each file alone can fill the 64 KiB cap. Together they exceed 512 KiB.
    let payload = "字符串".repeat(6);
    for i in 0..16 {
        let text: String = (1..=1200)
            .map(|line| format!("needle {i} {line} {payload}\n"))
            .collect();
        std::fs::write(root.join(format!("corpus/file_{i}.txt")), text).expect("file");
    }
    let result = rtk()
        .args(["grep", "--max", "400", "-rn", "needle", "corpus"])
        .output()
        .unwrap();
    assert!(result.status.success());
    let output = String::from_utf8_lossy(&result.stdout);
    assert_eq!(output.matches("rtk recall ").count(), 16);
    for line in output.lines().filter(|s| s.contains("+1175 more in ")) {
        let (_, path) = line.split_once("more in ").unwrap();
        let (file, _) = path.split_once(' ').unwrap();
        let i = file
            .strip_prefix("corpus/file_")
            .unwrap()
            .strip_suffix(".txt")
            .unwrap();
        let read = rtk()
            .args([
                "recall",
                line.split_once("rtk recall ")
                    .unwrap()
                    .1
                    .split_once(']')
                    .unwrap()
                    .0,
            ])
            .output()
            .unwrap();
        assert!(read.status.success());
        let text = String::from_utf8(read.stdout).unwrap();
        let mut lines = text.lines();
        assert!(lines.next_back().unwrap().starts_with("--- truncated:"));
        let mut count = 0;
        for (number, recovered) in (26..).zip(lines) {
            assert_eq!(
                recovered,
                format!("{file}:{number}:needle {i} {number} {payload}")
            );
            count += 1;
        }
        assert!(
            count >= 250,
            "expected a useful prefix for {file}, got {count}"
        );
    }
    assert_eq!(output.matches("+1175 more in ").count(), 16);
}
