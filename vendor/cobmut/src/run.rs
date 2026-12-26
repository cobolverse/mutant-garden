//! Running a cutlass suite against each mutant.

use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Mutex;
use std::time::{Duration, Instant};

use crate::mutate::Mutant;

#[derive(Debug, Clone, PartialEq)]
pub enum Outcome {
    /// A test failed: the suite noticed the bug. `by` is the first test that did.
    Killed { by: String, how: &'static str },
    /// Every test passed with the bug in place.
    Survived,
    /// The mutant didn't compile or parse; it says nothing about the tests.
    Invalid { why: String },
}

impl Outcome {
    pub fn label(&self) -> &'static str {
        match self {
            Outcome::Killed { .. } => "killed",
            Outcome::Survived => "survived",
            Outcome::Invalid { .. } => "invalid",
        }
    }
}

pub struct Runner {
    /// The cutlass command, e.g. ["python3", "/path/cutlass.py"].
    pub cutlass: Vec<String>,
    pub suites: Vec<PathBuf>,
    pub compiler: Option<String>,
    pub timeout: f64,
    pub includes: Vec<PathBuf>,
    pub extra: Vec<String>,
}

/// What one cutlass run said.
pub struct Run {
    pub passed: usize,
    pub failed: Vec<String>,
    pub errored: Vec<(String, String)>,
    pub compile_failed: bool,
    pub status: Option<i32>,
    pub output: String,
    pub seconds: f64,
}

impl Runner {
    pub fn run(&self, program: &Path) -> std::io::Result<Run> {
        let mut cmd = Command::new(&self.cutlass[0]);
        cmd.args(&self.cutlass[1..]);
        cmd.args(&self.suites);
        cmd.arg("--program").arg(program);
        if let Some(c) = &self.compiler {
            cmd.arg("-c").arg(c);
        }
        for i in &self.includes {
            cmd.arg("-I").arg(i);
        }
        cmd.arg("--timeout").arg(format!("{}", self.timeout));
        cmd.arg("--no-color");
        cmd.args(&self.extra);
        cmd.env("NO_COLOR", "1");
        let t0 = Instant::now();
        let out = cmd.output()?;
        let seconds = t0.elapsed().as_secs_f64();
        let stdout = String::from_utf8_lossy(&out.stdout).to_string();
        let stderr = String::from_utf8_lossy(&out.stderr).to_string();
        Ok(parse(&format!("{stdout}{stderr}"), out.status.code(), seconds))
    }
}

fn parse(output: &str, status: Option<i32>, seconds: f64) -> Run {
    let mut r = Run {
        passed: 0,
        failed: vec![],
        errored: vec![],
        compile_failed: output.contains("compile failed ("),
        status,
        output: output.to_string(),
        seconds,
    };
    let lines: Vec<&str> = output.lines().collect();
    for (n, l) in lines.iter().enumerate() {
        let t = l.trim_start();
        if !l.starts_with("  ") {
            continue;
        }
        if let Some(name) = t.strip_prefix("PASS  ") {
            let _ = name;
            r.passed += 1;
        } else if let Some(name) = t.strip_prefix("FAIL  ") {
            r.failed.push(name.trim().to_string());
        } else if let Some(name) = t.strip_prefix("ERROR  ") {
            let why = lines.get(n + 1).map(|s| s.trim().to_string()).unwrap_or_default();
            r.errored.push((name.trim().to_string(), why));
        }
    }
    r
}

impl Run {
    pub fn outcome(&self) -> Outcome {
        if self.status == Some(2) {
            return Outcome::Invalid {
                why: first_line(&self.output),
            };
        }
        if self.compile_failed && self.passed == 0 && self.failed.is_empty() {
            return Outcome::Invalid {
                why: "does not compile".into(),
            };
        }
        if let Some(t) = self.failed.first() {
            return Outcome::Killed {
                by: t.clone(),
                how: "fail",
            };
        }
        if let Some((t, why)) = self.errored.first() {
            let how = if why.contains("timed out") { "timeout" } else { "error" };
            return Outcome::Killed { by: t.clone(), how };
        }
        if self.status == Some(0) && self.passed > 0 {
            return Outcome::Survived;
        }
        Outcome::Invalid {
            why: format!("cutlass exited with {:?}: {}", self.status, first_line(&self.output)),
        }
    }
}

fn first_line(s: &str) -> String {
    s.lines()
        .find(|l| !l.trim().is_empty())
        .unwrap_or("")
        .trim()
        .to_string()
}

/// Write each mutant next to the program (so COPY and relative file names
/// behave as they do for the original), run the suites on it, and remove it.
pub fn run_all(
    runner: &Runner,
    program: &Path,
    mutants: &[Mutant],
    render: &(dyn Fn(&Mutant) -> String + Sync),
    precheck: &(dyn Fn(&str) -> Option<String> + Sync),
    jobs: usize,
    progress: &(dyn Fn(usize, &Mutant, &Outcome) + Sync),
) -> Vec<Outcome> {
    let next = AtomicUsize::new(0);
    let results: Mutex<Vec<Option<Outcome>>> = Mutex::new(vec![None; mutants.len()]);
    let dir = program
        .parent()
        .map(Path::to_path_buf)
        .unwrap_or_else(|| PathBuf::from("."));
    let ext = program
        .extension()
        .map(|s| format!(".{}", s.to_string_lossy()))
        .unwrap_or_default();
    let pid = std::process::id();
    std::thread::scope(|s| {
        for _ in 0..jobs.max(1) {
            s.spawn(|| loop {
                let n = next.fetch_add(1, Ordering::SeqCst);
                if n >= mutants.len() {
                    break;
                }
                let m = &mutants[n];
                let text = render(m);
                let outcome = if let Some(why) = precheck(&text) {
                    Outcome::Invalid { why }
                } else {
                    // short: cobc rejects file base names over 31 characters, and cutlass adds
                    // ".cutlass-" and its own pid to this one
                    let path = dir.join(format!(".cm{}-{}{ext}", pid % 1000, m.id));
                    match std::fs::write(&path, &text) {
                        Err(e) => Outcome::Invalid {
                            why: format!("cannot write {}: {e}", path.display()),
                        },
                        Ok(()) => {
                            let r = runner.run(&path);
                            let _ = std::fs::remove_file(&path);
                            match r {
                                Ok(run) => run.outcome(),
                                Err(e) => Outcome::Invalid {
                                    why: format!("cannot run cutlass: {e}"),
                                },
                            }
                        }
                    }
                };
                progress(n, m, &outcome);
                results.lock().unwrap()[n] = Some(outcome);
            });
        }
    });
    results.into_inner().unwrap().into_iter().map(|o| o.unwrap()).collect()
}

pub fn default_timeout(baseline: Duration) -> f64 {
    (baseline.as_secs_f64() * 5.0).max(10.0).ceil()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_cutlass_output() {
        let out = "Payroll calculations  (examples/payroll.cut -> x.cbl)\n  PASS  a normal week\n  FAIL  overtime\n        examples/payroll.cut:30: EXPECT WS-GROSS TO BE T-EXPECTED\n  ERROR  hangs\n        timed out after 10s (raise it with --timeout)\n3 tests: 1 passed, 1 failed, 1 errors (0.5s)\n";
        let r = parse(out, Some(1), 0.1);
        assert_eq!(r.passed, 1);
        assert_eq!(
            r.outcome(),
            Outcome::Killed {
                by: "overtime".into(),
                how: "fail"
            }
        );
        let r = parse("x\n  PASS  a\n  PASS  b\n", Some(0), 0.1);
        assert_eq!(r.outcome(), Outcome::Survived);
        let r = parse(
            "x\n  ERROR  a\n        compile failed (gnucobol):\n  ERROR  b\n",
            Some(1),
            0.1,
        );
        assert!(matches!(r.outcome(), Outcome::Invalid { .. }));
        let r = parse("x\n  ERROR  a\n        timed out after 10s\n", Some(1), 0.1);
        assert_eq!(
            r.outcome(),
            Outcome::Killed {
                by: "a".into(),
                how: "timeout"
            }
        );
    }
}
