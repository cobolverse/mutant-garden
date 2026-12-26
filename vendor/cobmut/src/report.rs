//! Text, JSON and Markdown reports.

use std::fmt::Write;

use crate::mutate::Mutant;
use crate::run::Outcome;

pub struct ProgramResult {
    pub program: String,
    pub suites: Vec<String>,
    pub mutants: Vec<Mutant>,
    pub outcomes: Vec<Outcome>,
}

#[derive(Default, Clone, Copy)]
pub struct Counts {
    pub killed: usize,
    pub survived: usize,
    pub invalid: usize,
}

impl Counts {
    pub fn of(outcomes: &[Outcome]) -> Counts {
        let mut c = Counts::default();
        for o in outcomes {
            match o {
                Outcome::Killed { .. } => c.killed += 1,
                Outcome::Survived => c.survived += 1,
                Outcome::Invalid { .. } => c.invalid += 1,
            }
        }
        c
    }
    pub fn add(self, o: Counts) -> Counts {
        Counts {
            killed: self.killed + o.killed,
            survived: self.survived + o.survived,
            invalid: self.invalid + o.invalid,
        }
    }
    /// Killed out of killed + survived, in percent; None with nothing to score.
    pub fn score(&self) -> Option<f64> {
        let n = self.killed + self.survived;
        (n > 0).then(|| 100.0 * self.killed as f64 / n as f64)
    }
}

pub fn score_text(c: &Counts) -> String {
    match c.score() {
        Some(s) => format!("{s:.1}% ({} of {} killed)", c.killed, c.killed + c.survived),
        None => "n/a (no valid mutants)".into(),
    }
}

pub fn diff(m: &Mutant, indent: &str) -> String {
    let mut s = String::new();
    for l in &m.applied.before {
        let _ = writeln!(s, "{indent}- {}", l.trim_end());
    }
    for l in &m.applied.after {
        let _ = writeln!(s, "{indent}+ {}", l.trim_end());
    }
    s
}

pub fn text(results: &[ProgramResult], verbose: bool) -> String {
    let mut s = String::new();
    let mut total = Counts::default();
    for r in results {
        let c = Counts::of(&r.outcomes);
        total = total.add(c);
        let _ = writeln!(s, "{}  ({})", r.program, r.suites.join(", "));
        let _ = writeln!(
            s,
            "  {} mutants: {} killed, {} survived, {} invalid",
            r.mutants.len(),
            c.killed,
            c.survived,
            c.invalid
        );
        let _ = writeln!(s, "  mutation score: {}", score_text(&c));
        let survivors: Vec<usize> = (0..r.mutants.len())
            .filter(|&i| r.outcomes[i] == Outcome::Survived)
            .collect();
        if !survivors.is_empty() {
            let _ = writeln!(s, "\n  Survived (the tests pass with this bug in place):");
            for i in survivors {
                let m = &r.mutants[i];
                let _ = writeln!(
                    s,
                    "  #{:<4} {}:{}:{}  {:<5} {}",
                    m.id,
                    r.program,
                    m.line,
                    m.col,
                    m.op.name(),
                    m.desc
                );
                s.push_str(&diff(m, "         "));
            }
        }
        if verbose {
            let _ = writeln!(s, "\n  Killed and invalid:");
            for (m, o) in r.mutants.iter().zip(&r.outcomes) {
                let what = match o {
                    Outcome::Killed { by, how } => format!("killed by \"{by}\" ({how})"),
                    Outcome::Invalid { why } => format!("invalid: {why}"),
                    Outcome::Survived => continue,
                };
                let _ = writeln!(
                    s,
                    "  #{:<4} {}:{}  {:<5} {}  {}",
                    m.id,
                    m.line,
                    m.col,
                    m.op.name(),
                    m.desc,
                    what
                );
            }
        }
        s.push('\n');
    }
    if results.len() > 1 {
        let _ = writeln!(s, "Total mutation score: {}", score_text(&total));
    }
    s
}

pub fn json(results: &[ProgramResult]) -> String {
    let mut s = String::from("{\n  \"programs\": [");
    let mut total = Counts::default();
    for (n, r) in results.iter().enumerate() {
        let c = Counts::of(&r.outcomes);
        total = total.add(c);
        if n > 0 {
            s.push(',');
        }
        let _ = write!(
            s,
            "\n    {{\"program\": {}, \"suites\": [{}], \"killed\": {}, \"survived\": {}, \"invalid\": {}, \"score\": {}, \"mutants\": [",
            q(&r.program),
            r.suites.iter().map(|x| q(x)).collect::<Vec<_>>().join(", "),
            c.killed,
            c.survived,
            c.invalid,
            num(c.score())
        );
        for (k, (m, o)) in r.mutants.iter().zip(&r.outcomes).enumerate() {
            if k > 0 {
                s.push(',');
            }
            let extra = match o {
                Outcome::Killed { by, how } => format!(", \"killed_by\": {}, \"how\": {}", q(by), q(how)),
                Outcome::Invalid { why } => format!(", \"why\": {}", q(why)),
                Outcome::Survived => String::new(),
            };
            let _ = write!(
                s,
                "\n      {{\"id\": {}, \"operator\": {}, \"line\": {}, \"col\": {}, \"lines\": [{}, {}], \"change\": {}, \"status\": {}{}, \"before\": [{}], \"after\": [{}]}}",
                m.id,
                q(m.op.name()),
                m.line,
                m.col,
                m.applied.first,
                m.applied.last,
                q(&m.desc),
                q(o.label()),
                extra,
                m.applied.before.iter().map(|l| q(l.trim_end())).collect::<Vec<_>>().join(", "),
                m.applied.after.iter().map(|l| q(l.trim_end())).collect::<Vec<_>>().join(", ")
            );
        }
        s.push_str("\n    ]}");
    }
    let _ = write!(
        s,
        "\n  ],\n  \"killed\": {}, \"survived\": {}, \"invalid\": {}, \"score\": {}\n}}\n",
        total.killed,
        total.survived,
        total.invalid,
        num(total.score())
    );
    s
}

pub fn markdown(results: &[ProgramResult]) -> String {
    let mut s = String::from("## cobmut mutation testing\n\n| Program | Mutants | Killed | Survived | Invalid | Score |\n|---|---|---|---|---|---|\n");
    for r in results {
        let c = Counts::of(&r.outcomes);
        let _ = writeln!(
            s,
            "| `{}` | {} | {} | {} | {} | {} |",
            r.program,
            r.mutants.len(),
            c.killed,
            c.survived,
            c.invalid,
            c.score().map_or("n/a".into(), |x| format!("{x:.1}%"))
        );
    }
    for r in results {
        let surv: Vec<_> = r
            .mutants
            .iter()
            .zip(&r.outcomes)
            .filter(|(_, o)| **o == Outcome::Survived)
            .collect();
        if surv.is_empty() {
            continue;
        }
        let _ = writeln!(s, "\n### Survivors in `{}`\n", r.program);
        for (m, _) in surv {
            let _ = writeln!(
                s,
                "- line {}, `{}`: {}\n\n```diff\n{}```",
                m.line,
                m.op.name(),
                m.desc,
                diff(m, "")
            );
        }
    }
    s
}

fn q(s: &str) -> String {
    let mut o = String::from("\"");
    for c in s.chars() {
        match c {
            '"' => o.push_str("\\\""),
            '\\' => o.push_str("\\\\"),
            '\n' => o.push_str("\\n"),
            '\r' => o.push_str("\\r"),
            '\t' => o.push_str("\\t"),
            c if (c as u32) < 0x20 => {
                let _ = write!(o, "\\u{:04x}", c as u32);
            }
            c => o.push(c),
        }
    }
    o.push('"');
    o
}

fn num(x: Option<f64>) -> String {
    x.map_or("null".into(), |v| format!("{v:.2}"))
}
