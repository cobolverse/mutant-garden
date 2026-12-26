//! cobmut: mutation testing for COBOL, on top of cutlass.

mod edit;
mod mutate;
mod report;
mod run;

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::time::Instant;

use mutate::{Mutant, Op};
use report::{Counts, ProgramResult};
use run::{Outcome, Runner};

const USAGE: &str = "\
cobmut: mutation testing for COBOL. It puts small bugs into a program one at a
time, runs your cutlass suites against each, and reports the bugs no test caught.

usage: cobmut [options] SUITE.cut|DIR ... [-- CUTLASS-ARGS]

  -c, --compiler NAME     cutlass compiler: gnucobol (default), gcobol, cobol2rust,
                          ferrobol, custom
  --cutlass PATH          cutlass.py (default: $CUTLASS, then cutlass or cutlass.py on PATH)
  --program FILE          mutate this program (default: each suite's PROGRAM)
  -I, --include DIR       copybook directory (passed to cutlass too)
  --ext PRESET            cobfront extensions for reading the program: ferrobol,
                          cobol2rust, all
  --ops LIST              operators to use, comma-separated (default: all);
                          --ops help lists them
  --lines A-B[,C-D...]    only mutate statements starting on these lines
  -j, --jobs N            mutants run in parallel (default: number of CPUs)
  --timeout SECONDS       per compile or run (default: 5x the clean run, at least 10)
  --list                  list the mutants with their diffs and stop
  --emit ID               print mutant ID's whole source and stop
  --emit-dir DIR          write every mutant to DIR/<program>.<id>.<ext> and stop
  --json FILE             write the results as JSON
  --markdown FILE         write a Markdown summary (for $GITHUB_STEP_SUMMARY)
  --fail-under PERCENT    exit 1 when the mutation score is below PERCENT
  -v, --verbose           also list killed and invalid mutants
  -q, --quiet             no progress lines
  -h, --help

Everything after -- goes to cutlass as is, e.g. -- --cobol2rust ../cobol2rust/cobol2rust.py

Exit status: 0 done (and the score met --fail-under), 1 below --fail-under,
2 usage error, a suite that fails without mutations, or nothing to run.";

struct Args {
    suites: Vec<PathBuf>,
    compiler: Option<String>,
    cutlass: Option<String>,
    program: Option<PathBuf>,
    includes: Vec<PathBuf>,
    ext: cobfront::Extensions,
    ops: Vec<Op>,
    lines: Vec<(u32, u32)>,
    jobs: usize,
    timeout: Option<f64>,
    list: bool,
    emit: Option<usize>,
    emit_dir: Option<PathBuf>,
    json: Option<PathBuf>,
    markdown: Option<PathBuf>,
    fail_under: Option<f64>,
    verbose: bool,
    quiet: bool,
    extra: Vec<String>,
}

fn usage_error(msg: &str) -> ExitCode {
    eprintln!("cobmut: {msg}\n(cobmut --help for usage)");
    ExitCode::from(2)
}

fn parse_args() -> Result<Option<Args>, String> {
    let mut a = Args {
        suites: vec![],
        compiler: None,
        cutlass: None,
        program: None,
        includes: vec![],
        ext: cobfront::Extensions::none(),
        ops: Op::ALL.to_vec(),
        lines: vec![],
        jobs: std::thread::available_parallelism().map(|n| n.get()).unwrap_or(2),
        timeout: None,
        list: false,
        emit: None,
        emit_dir: None,
        json: None,
        markdown: None,
        fail_under: None,
        verbose: false,
        quiet: false,
        extra: vec![],
    };
    let mut it = std::env::args().skip(1);
    while let Some(arg) = it.next() {
        let mut val = |name: &str| it.next().ok_or_else(|| format!("{name} needs a value"));
        match arg.as_str() {
            "-h" | "--help" => {
                println!("{USAGE}");
                return Ok(None);
            }
            "-c" | "--compiler" => a.compiler = Some(val(&arg)?),
            "--cutlass" => a.cutlass = Some(val(&arg)?),
            "--program" => a.program = Some(val(&arg)?.into()),
            "-I" | "--include" => a.includes.push(val(&arg)?.into()),
            "--ext" => {
                let v = val(&arg)?;
                a.ext = cobfront::Extensions::preset(&v).ok_or(format!("unknown --ext preset '{v}'"))?;
            }
            "--ops" => {
                let v = val(&arg)?;
                if v == "help" {
                    for o in Op::ALL {
                        println!("{:<6} {}", o.name(), o.about());
                    }
                    return Ok(None);
                }
                a.ops = v
                    .split(',')
                    .filter(|s| !s.trim().is_empty())
                    .map(|s| Op::parse(s).ok_or(format!("unknown operator '{s}' (--ops help lists them)")))
                    .collect::<Result<_, _>>()?;
            }
            "--lines" => {
                for r in val(&arg)?.split(',') {
                    let (x, y) = r.split_once('-').unwrap_or((r, r));
                    let p = |s: &str| s.trim().parse::<u32>().map_err(|_| format!("bad --lines range '{r}'"));
                    a.lines.push((p(x)?, p(y)?));
                }
            }
            "-j" | "--jobs" => a.jobs = val(&arg)?.parse().map_err(|_| "bad --jobs")?,
            "--timeout" => a.timeout = Some(val(&arg)?.parse().map_err(|_| "bad --timeout")?),
            "--list" => a.list = true,
            "--emit" => {
                a.emit = Some(
                    val(&arg)?
                        .trim_start_matches('#')
                        .parse()
                        .map_err(|_| "bad --emit id")?,
                )
            }
            "--emit-dir" => a.emit_dir = Some(val(&arg)?.into()),
            "--json" => a.json = Some(val(&arg)?.into()),
            "--markdown" => a.markdown = Some(val(&arg)?.into()),
            "--fail-under" => {
                a.fail_under = Some(
                    val(&arg)?
                        .trim_end_matches('%')
                        .parse()
                        .map_err(|_| "bad --fail-under")?,
                )
            }
            "-v" | "--verbose" => a.verbose = true,
            "-q" | "--quiet" => a.quiet = true,
            "--" => {
                a.extra = it.by_ref().collect();
            }
            s if s.starts_with('-') && s.len() > 1 => return Err(format!("unknown option {s}")),
            s => a.suites.push(s.into()),
        }
    }
    if a.suites.is_empty() {
        a.suites.push(".".into());
    }
    Ok(Some(a))
}

/// `.cut` files under the given paths.
fn find_suites(paths: &[PathBuf]) -> Result<Vec<PathBuf>, String> {
    let mut out = vec![];
    for p in paths {
        if p.is_dir() {
            let mut found = vec![];
            walk(p, &mut found);
            found.sort();
            out.extend(found);
        } else if p.exists() {
            out.push(p.clone());
        } else {
            return Err(format!("{}: no such file", p.display()));
        }
    }
    if out.is_empty() {
        return Err("no .cut suites found".into());
    }
    Ok(out)
}

fn walk(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(rd) = std::fs::read_dir(dir) else { return };
    for e in rd.flatten() {
        let p = e.path();
        let name = e.file_name().to_string_lossy().to_string();
        if name.starts_with('.') || name == "target" || name == "build" {
            continue;
        }
        if p.is_dir() {
            walk(&p, out);
        } else if name.ends_with(".cut") {
            out.push(p);
        }
    }
}

/// The program a suite tests: its `PROGRAM "file"`, or NAME.cbl next to it (as cutlass does).
fn suite_program(cut: &Path) -> Result<PathBuf, String> {
    let text = std::fs::read_to_string(cut).map_err(|e| format!("{}: {e}", cut.display()))?;
    let dir = cut.parent().unwrap_or(Path::new("."));
    for line in text.lines() {
        let code = line.split("*>").next().unwrap_or("");
        let t = code.trim_start();
        if t.len() > 7
            && t.is_char_boundary(7)
            && t[..7].eq_ignore_ascii_case("PROGRAM")
            && t[7..].starts_with([' ', '\t'])
        {
            let rest = t[7..].trim();
            if let Some(q) = rest.chars().next().filter(|c| *c == '"' || *c == '\'') {
                if let Some(end) = rest[1..].find(q) {
                    return Ok(dir.join(&rest[1..1 + end]));
                }
            }
        }
    }
    for ext in ["cbl", "cob", "CBL", "COB", "cobol"] {
        let p = cut.with_extension(ext);
        if p.exists() {
            return Ok(p);
        }
    }
    Err(format!(
        "{}: no PROGRAM \"file\" and no program next to it",
        cut.display()
    ))
}

fn cutlass_command(given: Option<&str>) -> Result<Vec<String>, String> {
    let env = std::env::var("CUTLASS").ok();
    let pick = given.map(String::from).or(env).or_else(|| {
        ["cutlass", "cutlass.py"].iter().find_map(|n| {
            std::env::var_os("PATH").and_then(|p| {
                std::env::split_paths(&p)
                    .map(|d| d.join(n))
                    .find(|f| f.is_file())
                    .map(|f| f.display().to_string())
            })
        })
    });
    let Some(c) = pick else {
        return Err("cutlass not found: pass --cutlass path/to/cutlass.py or set $CUTLASS".into());
    };
    if c.ends_with(".py") {
        let abs = std::fs::canonicalize(&c).map_err(|e| format!("{c}: {e}"))?;
        let py = std::env::var("PYTHON").unwrap_or_else(|_| "python3".into());
        Ok(vec![py, abs.display().to_string()])
    } else {
        Ok(c.split_whitespace().map(String::from).collect())
    }
}

fn include_dirs(program: &Path, extra: &[PathBuf]) -> Vec<PathBuf> {
    let dir = program.parent().unwrap_or(Path::new(".")).to_path_buf();
    let mut v = vec![dir.clone()];
    for d in ["copy", "copylib", "copybooks", "cpy"] {
        if dir.join(d).is_dir() {
            v.push(dir.join(d));
        }
    }
    v.extend(extra.iter().cloned());
    v
}

fn main() -> ExitCode {
    let args = match parse_args() {
        Ok(Some(a)) => a,
        Ok(None) => return ExitCode::SUCCESS,
        Err(e) => return usage_error(&e),
    };
    let need_cutlass = !args.list && args.emit.is_none() && args.emit_dir.is_none();
    // listing or emitting the mutants of one --program needs no suite
    let suites = if !need_cutlass && args.program.is_some() && args.suites == [PathBuf::from(".")] {
        vec![]
    } else {
        match find_suites(&args.suites) {
            Ok(s) => s,
            Err(e) => return usage_error(&e),
        }
    };

    // group the suites by the program they test
    let mut groups: BTreeMap<PathBuf, Vec<PathBuf>> = BTreeMap::new();
    if suites.is_empty() {
        let p = args.program.clone().unwrap();
        groups.insert(std::fs::canonicalize(&p).unwrap_or(p), vec![]);
    }
    for s in &suites {
        let prog = match &args.program {
            Some(p) => p.clone(),
            None => match suite_program(s) {
                Ok(p) => p,
                Err(e) => return usage_error(&e),
            },
        };
        let key = std::fs::canonicalize(&prog).unwrap_or(prog);
        groups.entry(key).or_default().push(s.clone());
    }

    let cutlass = if need_cutlass {
        match cutlass_command(args.cutlass.as_deref()) {
            Ok(c) => c,
            Err(e) => return usage_error(&e),
        }
    } else {
        vec![]
    };

    let mut results = vec![];
    for (program, suites) in &groups {
        let shown = rel(program);
        let bytes = match std::fs::read(program) {
            Ok(b) => b,
            Err(e) => return usage_error(&format!("{shown}: {e}")),
        };
        let text = cobfront::source::decode(&bytes);
        let incs = include_dirs(program, &args.includes);
        let opts = cobfront::Options {
            ext: args.ext.clone(),
            ..Default::default()
        };
        let parse = |t: &str| {
            let mut loader = cobfront::FsLoader {
                include_dirs: incs.clone(),
                ..Default::default()
            };
            cobfront::parse_source(t, &program.display().to_string(), &mut loader, &opts)
        };
        let parsed = parse(&text);
        let base_errors = parsed
            .diagnostics
            .iter()
            .filter(|d| d.severity == cobfront::Severity::Error)
            .count();
        if base_errors > 0 && !args.quiet {
            eprintln!("cobmut: {shown}: cobfront reports {base_errors} error(s); statements it could not read are not mutated");
            for d in parsed.render_diagnostics().iter().take(5) {
                eprintln!("  {d}");
            }
        }
        let src = mutate::Source::new(&text, &parsed);
        let mutants = mutate::mutants(
            &parsed,
            &src,
            &mutate::Options {
                ops: &args.ops,
                lines: &args.lines,
            },
        );

        if let Some(id) = args.emit {
            return match mutants.iter().find(|m| m.id == id) {
                Some(m) => {
                    print!("{}", src.render(&m.applied.text));
                    ExitCode::SUCCESS
                }
                None => usage_error(&format!("{shown} has no mutant #{id} ({} mutants)", mutants.len())),
            };
        }
        if let Some(dir) = &args.emit_dir {
            let stem = program.file_stem().unwrap_or_default().to_string_lossy().to_string();
            let ext = program
                .extension()
                .map(|e| format!(".{}", e.to_string_lossy()))
                .unwrap_or_default();
            if let Err(e) = std::fs::create_dir_all(dir) {
                return usage_error(&format!("{}: {e}", dir.display()));
            }
            for m in &mutants {
                let p = dir.join(format!("{stem}.{}{ext}", m.id));
                if let Err(e) = std::fs::write(&p, src.render(&m.applied.text)) {
                    return usage_error(&format!("{}: {e}", p.display()));
                }
            }
            println!("{shown}: {} mutants written to {}", mutants.len(), dir.display());
            continue;
        }
        if args.list {
            println!("{shown}: {} mutants", mutants.len());
            for m in &mutants {
                println!(
                    "#{:<4} {}:{}:{}  {:<5} {}",
                    m.id,
                    shown,
                    m.line,
                    m.col,
                    m.op.name(),
                    m.desc
                );
                print!("{}", report::diff(m, "       "));
            }
            continue;
        }

        let runner = Runner {
            cutlass: cutlass.clone(),
            suites: suites.clone(),
            compiler: args.compiler.clone(),
            timeout: args.timeout.unwrap_or(120.0),
            includes: args.includes.clone(),
            extra: args.extra.clone(),
        };
        // the suites must pass on the program as it is
        let t0 = Instant::now();
        let base = match runner.run(program) {
            Ok(r) => r,
            Err(e) => return usage_error(&format!("cannot run {}: {e}", cutlass.join(" "))),
        };
        if base.status != Some(0) || base.passed == 0 {
            eprintln!(
                "cobmut: {shown}: the suites must pass before mutation testing means anything; cutlass says:\n{}",
                base.output.trim_end()
            );
            return ExitCode::from(2);
        }
        let mut runner = runner;
        runner.timeout = args.timeout.unwrap_or_else(|| run::default_timeout(t0.elapsed()));
        if !args.quiet {
            eprintln!(
                "cobmut: {shown}: {} tests pass in {:.1}s; running {} mutants, {} at a time, timeout {}s",
                base.passed,
                base.seconds,
                mutants.len(),
                args.jobs,
                runner.timeout
            );
        }

        let done = std::sync::atomic::AtomicUsize::new(0);
        let total = mutants.len();
        let quiet = args.quiet;
        let progress = |_: usize, m: &Mutant, o: &Outcome| {
            let n = done.fetch_add(1, std::sync::atomic::Ordering::SeqCst) + 1;
            if !quiet {
                eprintln!(
                    "  [{n}/{total}] #{} {}:{} {} {}: {}",
                    m.id,
                    m.line,
                    m.col,
                    m.op.name(),
                    m.desc,
                    o.label()
                );
            }
        };
        let render = |m: &Mutant| src.render(&m.applied.text);
        let precheck = |t: &str| {
            let p = parse(t);
            let errs: Vec<String> = p
                .diagnostics
                .iter()
                .filter(|d| d.severity == cobfront::Severity::Error)
                .map(|d| d.render(&p.pre.files))
                .collect();
            (errs.len() > base_errors).then(|| format!("cobfront: {}", errs.last().unwrap()))
        };
        let outcomes = run::run_all(&runner, program, &mutants, &render, &precheck, args.jobs, &progress);
        results.push(ProgramResult {
            program: shown,
            suites: suites.iter().map(|s| rel(s)).collect(),
            mutants,
            outcomes,
        });
    }
    if !need_cutlass {
        return ExitCode::SUCCESS;
    }

    print!("{}", report::text(&results, args.verbose));
    if let Some(p) = &args.json {
        if let Err(e) = std::fs::write(p, report::json(&results)) {
            return usage_error(&format!("{}: {e}", p.display()));
        }
    }
    if let Some(p) = &args.markdown {
        if let Err(e) = std::fs::write(p, report::markdown(&results)) {
            return usage_error(&format!("{}: {e}", p.display()));
        }
    }
    let total = results
        .iter()
        .fold(Counts::default(), |c, r| c.add(Counts::of(&r.outcomes)));
    if let Some(min) = args.fail_under {
        match total.score() {
            Some(s) if s + 1e-9 >= min => {}
            Some(s) => {
                eprintln!("cobmut: mutation score {s:.1}% is below --fail-under {min}%");
                return ExitCode::from(1);
            }
            None => {
                eprintln!("cobmut: no valid mutants to score");
                return ExitCode::from(1);
            }
        }
    }
    ExitCode::SUCCESS
}

fn rel(p: &Path) -> String {
    let cwd = std::env::current_dir().ok().and_then(|c| std::fs::canonicalize(c).ok());
    let abs = std::fs::canonicalize(p).unwrap_or_else(|_| p.to_path_buf());
    if let Some(c) = cwd {
        if let Ok(r) = abs.strip_prefix(&c) {
            return r.display().to_string();
        }
    }
    p.display().to_string()
}
