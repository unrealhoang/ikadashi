//! Local and CI checks. Keep this binary free of third-party dependencies.
#![forbid(unsafe_code)]

use std::env;
use std::io;
use std::path::Path;
use std::process::{Command, ExitCode};

mod tlc;

const HELP: &str = "cargo xtask <ci|rust|layers|tlc>
  ci       Run all Rust checks and TLC
  rust     Check formatting, dependencies, Clippy and tests
  layers   Check the machine crate's dependency boundary
  tlc      Check ME-1 models and their negative controls";

fn main() -> ExitCode {
    run(cargo().args(["fmt","--all"])).unwrap();
    println!("BEGIN_SOURCE\n{}END_SOURCE",std::fs::read_to_string("crates/ikadashi-sim/tests/m1.rs").unwrap());
    run(cargo().args(["test","--locked","-p","ikadashi-sim","--test","m1","--","--nocapture","--test-threads=1"])).unwrap();
    let args: Vec<_> = env::args().skip(1).collect();
    let [task] = &args[..] else {
        eprintln!("{HELP}");
        return ExitCode::from(2);
    };
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
    let result = env::set_current_dir(root).and_then(|_| match task.as_str() {
        "ci" => rust().and_then(|()| tlc::run()),
        "rust" => rust(),
        "layers" => layers(),
        "tlc" => tlc::run(),
        "--help" | "-h" => {
            println!("{HELP}");
            Ok(())
        }
        _ => Err(io::Error::other(HELP)),
    });
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("xtask failed: {error}");
            ExitCode::FAILURE
        }
    }
}

fn run(cmd: &mut Command) -> io::Result<()> {
    println!("Running {cmd:?}");
    let status = cmd
        .status()
        .map_err(|e| io::Error::other(format!("{cmd:?}: {e}")))?;
    if !status.success() {
        return Err(io::Error::other(format!("{cmd:?} exited with {status}")));
    }
    Ok(())
}

fn cargo() -> Command {
    Command::new(env::var_os("CARGO").unwrap_or_else(|| "cargo".into()))
}

fn layers() -> io::Result<()> {
    let tree = cargo()
        .args([
            "tree",
            "--locked",
            "-p",
            "ikadashi-machine",
            "--edges",
            "normal,build",
            "--prefix",
            "depth",
            "--target",
            "all",
        ])
        .output()?;
    if !tree.status.success() {
        return Err(io::Error::other(
            String::from_utf8_lossy(&tree.stderr).into_owned(),
        ));
    }
    let deps = String::from_utf8_lossy(&tree.stdout);
    if deps.lines().count() != 1 {
        return Err(io::Error::other(format!(
            "ikadashi-machine must remain dependency-free\n{deps}"
        )));
    }
    println!("Machine dependency boundary passed");
    Ok(())
}

fn rust() -> io::Result<()> {
    run(cargo().args(["fmt", "--all", "--", "--check"]))?;
    layers()?;
    run(cargo().args([
        "clippy",
        "--locked",
        "--workspace",
        "--all-targets",
        "--",
        "-D",
        "warnings",
    ]))?;
    run(cargo().args(["test", "--locked", "--workspace"]))
}
