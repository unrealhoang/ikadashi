use std::{env, fs, io, path::Path, process::Command};

const URL: &str = "https://github.com/tlaplus/tlaplus/releases/download/v1.7.4/tla2tools.jar";
const SHA: &str = "936a262061c914694dfd669a543be24573c45d5aa0ff20a8b96b23d01e050e88";

fn verify(path: &Path) -> io::Result<()> {
    let result = Command::new("sha256sum").arg(path).output()?;
    if !result.status.success()
        || String::from_utf8_lossy(&result.stdout)
            .split_whitespace()
            .next()
            != Some(SHA)
    {
        return Err(io::Error::other(format!(
            "SHA-256 verification failed for {}",
            path.display()
        )));
    }
    Ok(())
}

pub(super) fn run() -> io::Result<()> {
    fs::create_dir_all(".tools")?;
    let work = Path::new(".tools").join(format!("tlc-{}", std::process::id()));
    fs::create_dir(&work)?;
    let result = suite(&work);
    result.and(fs::remove_dir_all(work))
}

fn suite(work: &Path) -> io::Result<()> {
    let jar = env::current_dir()?.join(".tools/tla2tools.jar");
    if jar.try_exists()? {
        verify(&jar)?;
    } else {
        let download = work.join("download.jar");
        super::run(
            Command::new("curl")
                .args(["-fsSL", "--retry", "3", URL, "-o"])
                .arg(&download),
        )?;
        verify(&download)?;
        fs::rename(download, &jar)?;
    }

    for entry in fs::read_dir("spec/me1")? {
        let entry = entry?;
        let path = entry.path();
        if matches!(
            path.extension().and_then(|ext| ext.to_str()),
            Some("cfg" | "tla")
        ) {
            fs::copy(&path, work.join(entry.file_name()))?;
        }
    }
    for (model, config, violation) in [
        ("ReadyPrefix", "ReadyPrefix", None),
        ("ReadyPrefix", "SkipEmpty", Some("PrefixSafe")),
        ("Publication", "Publication", None),
        ("Publication", "Unsafe", Some("Recoverable")),
        ("ReadyPrefix", "EarlyRelease", Some("PrefixSafe")),
        ("Publication", "RepeatEffect", Some("AtMostOnce")),
        ("Replacement", "Replacement", None),
        ("Replacement", "ByIndex", Some("Truthful")),
        ("Composition", "Composition", None),
        ("Composition", "Volatile", Some("Ordered")),
        ("Composition", "Stale", Some("Ordered")),
        ("Composition", "Gap", Some("Sequential")),
        ("Composition", "BookOnly", Some("Recoverable")),
        ("Composition", "Reset", Some("Sequential")),
        ("Composition", "Rollback", Some("Recoverable")),
    ] {
        println!("Checking {model} with {config}.cfg");
        let output = Command::new("java")
            .current_dir(work)
            .args(["-XX:+UseParallelGC", "-cp"])
            .arg(&jar)
            .args([
                "tlc2.TLC",
                "-workers",
                "1",
                "-config",
                &format!("{config}.cfg"),
                model,
            ])
            .output()?;
        let log = String::from_utf8_lossy(&output.stdout);
        match violation {
            None if output.status.success() => {
                if let Some(line) = log
                    .lines()
                    .rev()
                    .find(|l| l.contains("distinct states found"))
                {
                    println!("{line}");
                }
            }
            Some(name)
                if output.status.code() == Some(12)
                    && log
                        .lines()
                        .any(|l| l == format!("Error: Invariant {name} is violated.")) =>
            {
                println!("Expected counterexample for {name}");
                for line in log.lines().filter(|l| l.starts_with("State ")) {
                    println!("{line}");
                }
            }
            _ => {
                return Err(io::Error::other(format!(
                    "unexpected TLC result ({})\n{log}\n{}",
                    output.status,
                    String::from_utf8_lossy(&output.stderr)
                )));
            }
        }
    }
    Ok(())
}
