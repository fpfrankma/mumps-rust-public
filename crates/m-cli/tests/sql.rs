//! `m --sql` as a program: alone, and while another one has the database open. The answers themselves are tested in m-sql.

use std::path::Path;
use std::process::{Command, Stdio};

const DATA: &str = "test\n24-DEC-2026 00:00:00 ZWR
^DIC(100,0)=\"ANIMAL^100\"
^DIC(100,0,\"GL\")=\"^ZOO(\"
^DD(100,.01,0)=\"NAME^F^^0;1\"
^DD(100,1,0)=\"SEX^S^M:MALE;F:FEMALE;^0;2\"
^ZOO(1,0)=\"LEO^M\"
^ZOO(2,0)=\"ADA^F\"
^ZOO(3,0)=\"J\"_$C(220)_\"RG^M\"
";

fn m(dir: &Path, args: &[&str]) -> (Option<i32>, Vec<u8>, String) {
    let o = Command::new(env!("CARGO_BIN_EXE_m")).args(["--db", "db"]).args(args).current_dir(dir).stdin(Stdio::null()).output().unwrap();
    (o.status.code(), o.stdout, String::from_utf8_lossy(&o.stderr).replace("\r\n", "\n"))
}

#[test]
fn alone_and_beside_a_server() {
    let dir = std::env::temp_dir().join(format!("m-sql-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("d.zwr"), DATA).unwrap();
    std::fs::write(dir.join("HALT.m"), "HALT H\n").unwrap();
    assert_eq!(m(&dir, &["--load-zwr", "d.zwr", "-run", "HALT"]).0, Some(0));

    let ask = || {
        // The name with a byte that is not UTF-8 comes as it is stored.
        let all = b"name\tsex_text\nLEO\tMALE\nADA\tFEMALE\nJ\xDCRG\tMALE\n".to_vec();
        assert_eq!(m(&dir, &["--sql", "select name, sex_text from animal"]), (Some(0), all, String::new()));
        let (code, out, err) = m(&dir, &["--sql", "select nam from animal"]);
        assert_eq!((code, out.len(), &err[..]), (Some(1), 0, "m: animal has no column nam; SHOW COLUMNS FROM animal lists them\n"));
    };
    ask();
    let mut server = Command::new(env!("CARGO_BIN_EXE_m")).args(["--db", "db", "--server"]).current_dir(&dir).stderr(Stdio::null()).spawn().unwrap();
    let end = std::time::Instant::now() + std::time::Duration::from_secs(20);
    while !dir.join("db/m.server").exists() {
        assert!(std::time::Instant::now() < end, "no server");
        std::thread::sleep(std::time::Duration::from_millis(20));
    }
    ask();
    assert_eq!(m(&dir, &["--stop"]).0, Some(0));
    server.wait().unwrap();
    ask();

    let (code, _, err) = m(&dir, &["--sql", "show tables", "-run", "HALT"]);
    // Everything behind -run LABEL belongs to the routine, but the options before it count.
    assert!(code != Some(0) && err.contains("do not go together"), "{err}");
    std::fs::remove_dir_all(&dir).unwrap();
}
