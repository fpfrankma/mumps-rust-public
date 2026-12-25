//! `m --check` on files made here. That the errors and their places are YottaDB's is what m-parse's own tests are for.

use std::path::Path;
use std::process::Command;

fn check(dir: &Path, args: &[&str]) -> (Option<i32>, String, String) {
    let o = Command::new(env!("CARGO_BIN_EXE_m")).arg("--check").args(args).current_dir(dir).output().unwrap();
    let text = |b: &[u8]| String::from_utf8_lossy(b).replace("\r\n", "\n").replace('\\', "/");
    (o.status.code(), text(&o.stdout), text(&o.stderr))
}

#[test]
fn files_and_folders() {
    let dir = std::env::temp_dir().join(format!("m-check-{}", std::process::id()));
    std::fs::create_dir_all(dir.join("sub")).unwrap();
    let put = |n: &str, t: &str| std::fs::write(dir.join(n), t).unwrap();
    put("GOOD.m", "GOOD ;\n W 1,!\n Q\n");
    put("BAD.m", "BAD ;\r\n W 1+\r\n D NOWHERE\r\n Q\r\n");
    put("sub/_X.m", "%X ;\n S A=(1\n Q\n");
    put("sub/notes.txt", " W 1+\n");

    assert_eq!(check(&dir, &["GOOD.m"]), (Some(0), String::new(), "1 files, 0 with errors, 0 errors\n".into()));

    let (code, out, err) = check(&dir, &["."]);
    assert_eq!(out, "./BAD.m:2:6: RHMISSING Right-hand side of expression expected
./BAD.m:3:4: LABELMISSING Label referenced but not defined: NOWHERE
./sub/_X.m:2:8: RPARENMISSING Right parenthesis expected
");
    assert_eq!((code, err.as_str()), (Some(1), "3 files, 2 with errors, 3 errors\n"));

    // Other files count as callers: SUB may be alone, or the helper of a routine that has NEWed A.
    put("sub/A.m", "A N A D SUB Q\nSUB S A=1 Q\n");
    assert_eq!(check(&dir, &["--leaks", "sub/A.m"]), (Some(0), String::new(), "1 files, 0 with errors, 0 errors, 0 variables not NEWed\n".into()));
    put("sub/B.m", "B D SUB^A Q\n");
    let (code, out, _) = check(&dir, &["--leaks", "sub/A.m", "sub/B.m"]);
    assert_eq!((code, out.as_str()), (Some(1), "sub/A.m:2:5: NOTNEWED A is changed but never NEWed, so it stays changed for the callers of SUB\n"));

    // A file that is named counts, whatever it is called. One that is not there is a mistake, not a clean bill.
    assert_eq!(check(&dir, &["sub/notes.txt"]).0, Some(1));
    let (code, out, err) = check(&dir, &["GOOD.m", "GONE.m"]);
    assert!(code != Some(0) && out.is_empty() && err.contains("GONE.m"), "{code:?} {err}");
    std::fs::remove_dir_all(&dir).unwrap();
}
