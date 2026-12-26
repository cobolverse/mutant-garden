//! Mutation operators. cobfront supplies the statements (with where each one
//! starts and ends) and the tokens (with their positions); each operator looks
//! at a statement's own tokens, not those of statements nested in it, and turns
//! one small change into text edits on the original source.

use std::collections::{HashMap, HashSet};

use cobfront::ast::{DataItem, PicCategory, Program, RelOp, Statement, Stmt};
use cobfront::lexer::{TokKind, Token};
use cobfront::Parsed;

use crate::edit::{apply, Applied, Edit};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Op {
    Ror,
    Lcr,
    Neg,
    Aor,
    Verb,
    Move,
    Const,
    Del,
}

impl Op {
    pub const ALL: [Op; 8] = [
        Op::Ror,
        Op::Lcr,
        Op::Neg,
        Op::Aor,
        Op::Verb,
        Op::Move,
        Op::Const,
        Op::Del,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Op::Ror => "ror",
            Op::Lcr => "lcr",
            Op::Neg => "neg",
            Op::Aor => "aor",
            Op::Verb => "verb",
            Op::Move => "move",
            Op::Const => "const",
            Op::Del => "del",
        }
    }

    pub fn about(self) -> &'static str {
        match self {
            Op::Ror => "relational operator: > to >= and <=, = to <>, ...",
            Op::Lcr => "logical connector: AND to OR and back",
            Op::Neg => "IF condition negated: IF c to IF NOT (c)",
            Op::Aor => "arithmetic operator: + to -, * to / and back",
            Op::Verb => "arithmetic verb: ADD to SUBTRACT, MULTIPLY to DIVIDE and back",
            Op::Move => "MOVE source replaced by ZERO (or 1 or SPACE if it was zero)",
            Op::Const => "numeric literal plus or minus one in its last digit",
            Op::Del => "statement replaced by CONTINUE",
        }
    }

    pub fn parse(s: &str) -> Option<Op> {
        Op::ALL
            .iter()
            .copied()
            .find(|o| o.name().eq_ignore_ascii_case(s.trim()))
    }
}

#[derive(Debug, Clone)]
pub struct Mutant {
    pub id: usize,
    pub op: Op,
    pub line: u32,
    pub col: u32,
    /// What changed, for the report: "`>` to `>=`".
    pub desc: String,
    pub applied: Applied,
}

/// The program as text, split into lines the way cobfront numbers them.
pub struct Source {
    pub lines: Vec<String>,
    /// 72 for fixed format, None for free and variable.
    pub limit: Option<usize>,
    pub crlf: bool,
}

impl Source {
    pub fn new(text: &str, parsed: &Parsed) -> Source {
        let crlf = text.contains("\r\n");
        let lines = text
            .split('\n')
            .map(|l| l.strip_suffix('\r').unwrap_or(l).to_string())
            .collect();
        let limit = match parsed.pre.format {
            Some(cobfront::source::SourceFormat::Fixed) | None => Some(72),
            _ => None,
        };
        Source { lines, limit, crlf }
    }

    pub fn render(&self, lines: &[String]) -> String {
        lines.join(if self.crlf { "\r\n" } else { "\n" })
    }
}

/// Words after which `(` opens an expression rather than a subscript.
const EXPR_WORDS: &[&str] = &[
    "IF", "UNTIL", "AND", "OR", "NOT", "WHEN", "IS", "THAN", "TO", "EQUAL", "FROM", "BY", "INTO", "TIMES", "VARYING",
    "ALSO", "THEN", "EVALUATE", "GIVING", "MOVE",
];

pub struct Options<'a> {
    pub ops: &'a [Op],
    /// Only mutate statements starting on these lines (inclusive ranges); empty = all.
    pub lines: &'a [(u32, u32)],
}

pub fn mutants(parsed: &Parsed, src: &Source, opts: &Options) -> Vec<Mutant> {
    let toks = &parsed.pre.tokens;
    let mut at: HashMap<(u32, u32), usize> = HashMap::new();
    for (i, t) in toks.iter().enumerate() {
        if t.pos.file == 0 {
            at.entry((t.pos.line, t.pos.col)).or_insert(i);
        }
    }
    // statements, each with the data names its program can see
    let mut scopes: Vec<HashMap<String, Option<PicCategory>>> = vec![];
    let mut stmts: Vec<&Statement> = vec![];
    let mut scope_of: Vec<usize> = vec![];
    for p in &parsed.unit.programs {
        collect(p, &HashMap::new(), &mut stmts, &mut scope_of, &mut scopes);
    }
    // each statement's token range, by index
    let ranges: Vec<Option<(usize, usize)>> = stmts
        .iter()
        .map(|s| {
            if s.pos.file != 0 || s.end.file != 0 {
                return None;
            }
            let a = *at.get(&(s.pos.line, s.pos.col))?;
            let b = *at.get(&(s.end.line, s.end.col))?;
            (a <= b).then_some((a, b))
        })
        .collect();

    let mut cands: Vec<(Op, u32, u32, String, Vec<Edit>)> = vec![];
    for (n, st) in stmts.iter().enumerate() {
        let Some((a, b)) = ranges[n] else { continue };
        let cx = Cx {
            toks,
            src,
            cats: &scopes[scope_of[n]],
        };
        if !opts.lines.is_empty() && !opts.lines.iter().any(|&(x, y)| st.pos.line >= x && st.pos.line <= y) {
            continue;
        }
        let mut inner = vec![false; b - a + 1];
        for (m, r) in ranges.iter().enumerate() {
            if let Some((c, d)) = *r {
                if m != n && c >= a && d <= b && (c, d) != (a, b) {
                    for x in c..=d {
                        inner[x - a] = true;
                    }
                }
            }
        }
        let own: Vec<usize> = (a..=b).filter(|&i| !inner[i - a] && toks[i].pos.file == 0).collect();
        if own.is_empty() {
            continue;
        }
        let mut out = |op: Op, tok: usize, desc: String, edits: Option<Vec<Edit>>| {
            if let Some(e) = edits {
                if opts.ops.contains(&op) {
                    cands.push((op, toks[tok].pos.line, toks[tok].pos.col, desc, e));
                }
            }
        };
        cx.ror(st, &own, &mut out);
        cx.lcr(st, &own, &mut out);
        cx.neg(st, &own, &mut out);
        cx.aor(st, &own, &mut out);
        cx.verb(st, &own, &mut out);
        cx.mov(st, &own, &mut out);
        cx.constant(st, &own, &mut out);
        cx.del(st, a, b, &mut out);
    }

    cands.sort_by_key(|x| (x.1, x.2, x.0));
    let mut seen = HashSet::new();
    let mut out = vec![];
    for (op, line, col, desc, edits) in cands {
        let Some(applied) = apply(&src.lines, src.limit, &edits) else {
            continue;
        };
        if applied.text == src.lines || !seen.insert(applied.text.clone()) {
            continue;
        }
        out.push(Mutant {
            id: out.len() + 1,
            op,
            line,
            col,
            desc,
            applied,
        });
    }
    out
}

fn collect<'a>(
    p: &'a Program,
    outer: &HashMap<String, Option<PicCategory>>,
    stmts: &mut Vec<&'a Statement>,
    scope_of: &mut Vec<usize>,
    scopes: &mut Vec<HashMap<String, Option<PicCategory>>>,
) {
    let mut cats = outer.clone();
    let d = &p.data;
    for item in d.working_storage.iter().chain(&d.local_storage).chain(&d.linkage) {
        data(item, &mut cats);
    }
    for f in &d.files {
        for item in &f.records {
            data(item, &mut cats);
        }
    }
    let own = p.statements();
    scope_of.extend(std::iter::repeat_n(scopes.len(), own.len()));
    stmts.extend(own);
    scopes.push(cats.clone());
    for n in &p.nested {
        collect(n, &cats, stmts, scope_of, scopes);
    }
}

fn data(item: &DataItem, cats: &mut HashMap<String, Option<PicCategory>>) {
    if let Some(n) = &item.name {
        if item.level != 88 {
            use cobfront::ast::Usage;
            let cat = match (&item.picture, &item.usage) {
                (Some(p), _) => Some(p.category),
                // BINARY-LONG, COMP-1, INDEX...: numeric with no PICTURE
                (
                    None,
                    Some(
                        Usage::Binary
                        | Usage::NativeBinary { .. }
                        | Usage::Packed
                        | Usage::PackedUnsigned
                        | Usage::Float { .. }
                        | Usage::FixedBinary { .. }
                        | Usage::Index,
                    ),
                ) => Some(PicCategory::Numeric),
                (None, Some(Usage::Pointer { .. } | Usage::Other { .. })) => {
                    // neither ZERO-or-1 nor SPACE is sure to fit: no MOVE mutant
                    cats.insert(n.clone(), Some(PicCategory::Boolean));
                    return children(item, cats);
                }
                _ => None,
            };
            cats.insert(n.clone(), cat);
        }
    }
    children(item, cats);
}

fn children(item: &DataItem, cats: &mut HashMap<String, Option<PicCategory>>) {
    for c in &item.children {
        data(c, cats);
    }
}

struct Cx<'a> {
    toks: &'a [Token],
    src: &'a Source,
    cats: &'a HashMap<String, Option<PicCategory>>,
}

type Out<'o> = dyn FnMut(Op, usize, String, Option<Vec<Edit>>) + 'o;

fn kind(s: &Stmt) -> &'static str {
    match s {
        Stmt::If { .. } => "IF",
        Stmt::Evaluate { .. } => "EVALUATE",
        Stmt::Perform { .. } => "PERFORM",
        Stmt::Search { .. } => "SEARCH",
        Stmt::Compute { .. } => "COMPUTE",
        Stmt::Add { .. } => "ADD",
        Stmt::Subtract { .. } => "SUBTRACT",
        Stmt::Multiply { .. } => "MULTIPLY",
        Stmt::Divide { .. } => "DIVIDE",
        Stmt::Move { .. } => "MOVE",
        Stmt::Set { .. } => "SET",
        Stmt::Initialize { .. } => "INITIALIZE",
        Stmt::String { .. } => "STRING",
        Stmt::Unstring { .. } => "UNSTRING",
        Stmt::Inspect { .. } => "INSPECT",
        Stmt::Call { .. } => "CALL",
        Stmt::Write { .. } => "WRITE",
        Stmt::Rewrite { .. } => "REWRITE",
        Stmt::Start { .. } => "START",
        _ => "",
    }
}

impl<'a> Cx<'a> {
    fn t(&self, i: usize) -> &Token {
        &self.toks[i]
    }

    fn word(&self, i: usize, w: &str) -> bool {
        let t = self.t(i);
        t.kind == TokKind::Word && t.up == w
    }

    /// An edit replacing token `i` as written, if the source really has it there.
    fn edit(&self, i: usize, with: &str) -> Option<Edit> {
        let t = self.t(i);
        if t.pos.file != 0 || t.text.contains('\n') {
            return None;
        }
        let line = self.src.lines.get(t.pos.line as usize - 1)?;
        let len = t.text.chars().count();
        let found: String = line.chars().skip(t.pos.col as usize - 1).take(len).collect();
        if found != t.text {
            return None; // REPLACE or COPY REPLACING put it there
        }
        Some(Edit {
            line: t.pos.line,
            col: t.pos.col,
            len,
            with: with.to_string(),
        })
    }

    fn edits(&self, list: &[(usize, String)]) -> Option<Vec<Edit>> {
        list.iter().map(|(i, w)| self.edit(*i, w)).collect()
    }

    /// Replace a run of tokens with `with`: one edit when they share a line,
    /// so `IS GREATER THAN 5` becomes `IS > 5`, not `IS >      5`.
    fn span(&self, toks: &[usize], with: &str) -> Option<Vec<Edit>> {
        let mut list = vec![(toks[0], with.to_string())];
        list.extend(toks[1..].iter().map(|&i| (i, String::new())));
        let edits = self.edits(&list)?;
        let (f, l) = (&edits[0], edits.last().unwrap());
        if edits.iter().all(|e| e.line == f.line) {
            let len = (l.col - f.col) as usize + l.len;
            return Some(vec![Edit {
                line: f.line,
                col: f.col,
                len,
                with: with.to_string(),
            }]);
        }
        Some(edits)
    }

    fn text(&self, idx: &[usize]) -> String {
        idx.iter()
            .map(|&i| self.t(i).text.as_str())
            .collect::<Vec<_>>()
            .join(" ")
    }

    /// own[k..] while the tokens follow each other with no nested statement between.
    fn run(&self, own: &[usize], k: usize) -> usize {
        let mut e = k;
        while e + 1 < own.len() && own[e + 1] == own[e] + 1 {
            e += 1;
        }
        e
    }

    // ---- relational operators -------------------------------------------------

    /// A relational phrase starting at own[k]: (last own index of it, relation).
    fn relation(&self, own: &[usize], k: usize) -> Option<(usize, RelOp)> {
        let t = self.t(own[k]);
        let next = |j: usize, w: &str| j + 1 < own.len() && own[j + 1] == own[j] + 1 && self.word(own[j + 1], w);
        if t.kind == TokKind::Op {
            let r = match t.up.as_str() {
                "=" => RelOp::Eq,
                "<>" => RelOp::Ne,
                "<" => RelOp::Lt,
                ">" => RelOp::Gt,
                "<=" => RelOp::Le,
                ">=" => RelOp::Ge,
                _ => return None,
            };
            return Some((k, r));
        }
        if t.kind != TokKind::Word {
            return None;
        }
        let mut j = k;
        let r = match t.up.as_str() {
            "GREATER" | "LESS" => {
                let gt = t.up == "GREATER";
                if next(j, "THAN") {
                    j += 1;
                }
                if next(j, "OR") && j + 2 < own.len() && own[j + 2] == own[j + 1] + 1 && self.word(own[j + 2], "EQUAL")
                {
                    j += 2;
                    if next(j, "TO") {
                        j += 1;
                    }
                    if gt {
                        RelOp::Ge
                    } else {
                        RelOp::Le
                    }
                } else if gt {
                    RelOp::Gt
                } else {
                    RelOp::Lt
                }
            }
            "EQUAL" | "EQUALS" => {
                if next(j, "TO") {
                    j += 1;
                }
                RelOp::Eq
            }
            _ => return None,
        };
        Some((j, r))
    }

    fn ror(&self, st: &Statement, own: &[usize], out: &mut Out) {
        // SEARCH ALL takes only = (and AND)
        if matches!(st.stmt, Stmt::Compute { .. } | Stmt::Search { all: true, .. }) || kind(&st.stmt).is_empty() {
            return;
        }
        let mut k = 0;
        while k < own.len() {
            let Some((end, mut rel)) = self.relation(own, k) else {
                k += 1;
                continue;
            };
            let mut start = k;
            if k > 0 && own[k - 1] + 1 == own[k] && self.word(own[k - 1], "NOT") {
                start = k - 1;
                rel = rel.negate();
            }
            let span = &own[start..=end];
            let was = self.text(span);
            let alts: &[RelOp] = match rel {
                RelOp::Gt => &[RelOp::Ge, RelOp::Le],
                RelOp::Ge => &[RelOp::Gt, RelOp::Lt],
                RelOp::Lt => &[RelOp::Le, RelOp::Ge],
                RelOp::Le => &[RelOp::Lt, RelOp::Gt],
                RelOp::Eq => &[RelOp::Ne],
                RelOp::Ne => &[RelOp::Eq],
            };
            for &alt in alts {
                out(
                    Op::Ror,
                    span[0],
                    format!("`{was}` to `{}`", alt.symbol()),
                    self.span(span, alt.symbol()),
                );
            }
            k = end + 1;
        }
    }

    // ---- logical connectors ---------------------------------------------------

    fn lcr(&self, st: &Statement, own: &[usize], out: &mut Out) {
        if !matches!(kind(&st.stmt), "IF" | "EVALUATE" | "PERFORM" | "SEARCH")
            || matches!(st.stmt, Stmt::Search { all: true, .. })
        {
            return;
        }
        for (k, &i) in own.iter().enumerate() {
            let to = if self.word(i, "AND") {
                "OR"
            } else if self.word(i, "OR") {
                // GREATER OR EQUAL is a relation, not a connector
                if k + 1 < own.len() && self.word(own[k + 1], "EQUAL") {
                    continue;
                }
                "AND"
            } else {
                continue;
            };
            out(
                Op::Lcr,
                i,
                format!("`{}` to `{to}`", self.t(i).text),
                self.edits(&[(i, to.to_string())]),
            );
        }
    }

    // ---- IF negation -----------------------------------------------------------

    fn neg(&self, st: &Statement, own: &[usize], out: &mut Out) {
        if !matches!(st.stmt, Stmt::If { .. }) || !self.word(own[0], "IF") {
            return;
        }
        let stop = |i: usize| {
            let t = self.t(i);
            t.kind == TokKind::Period
                || (t.kind == TokKind::Word && matches!(t.up.as_str(), "THEN" | "ELSE" | "END-IF" | "NEXT"))
        };
        let e = self.run(own, 0);
        let last = own[1..=e].iter().take_while(|&&i| !stop(i)).count();
        if last == 0 {
            return;
        }
        let (f, l) = (own[1], own[last]);
        let cond = self.text(&own[1..=last]);
        let edits = if f == l {
            self.edits(&[(f, format!("NOT ({})", self.t(f).text))])
        } else {
            self.edits(&[
                (f, format!("NOT ({}", self.t(f).text)),
                (l, format!("{})", self.t(l).text)),
            ])
        };
        out(Op::Neg, f, format!("`IF {cond}` to `IF NOT ({cond})`"), edits);
    }

    // ---- arithmetic operators --------------------------------------------------

    fn operand_end(&self, i: usize) -> bool {
        let t = self.t(i);
        match t.kind {
            TokKind::Number | TokKind::Literal | TokKind::RParen => true,
            TokKind::Word => !EXPR_WORDS.contains(&t.up.as_str()) && t.up != "COMPUTE",
            _ => false,
        }
    }

    fn aor(&self, st: &Statement, own: &[usize], out: &mut Out) {
        if !matches!(kind(&st.stmt), "IF" | "EVALUATE" | "PERFORM" | "SEARCH" | "COMPUTE") {
            return;
        }
        let mut from = 1;
        if matches!(st.stmt, Stmt::Compute { .. }) {
            // the expression starts after the = (or EQUAL)
            match own.iter().position(|&i| self.t(i).up == "=" || self.word(i, "EQUAL")) {
                Some(p) => from = p + 2,
                None => return,
            }
        }
        for k in from.max(1)..own.len() {
            let i = own[k];
            let t = self.t(i);
            if t.kind != TokKind::Op || own[k - 1] + 1 != i || !self.operand_end(own[k - 1]) {
                continue;
            }
            let to = match t.up.as_str() {
                "+" => "-",
                "-" => "+",
                "*" => "/",
                "/" => "*",
                _ => continue,
            };
            out(
                Op::Aor,
                i,
                format!("`{}` to `{to}`", t.text),
                self.edits(&[(i, to.to_string())]),
            );
        }
    }

    // ---- arithmetic verbs --------------------------------------------------------

    /// The first own token at parenthesis depth 0 that is one of `words`.
    fn find(&self, own: &[usize], words: &[&str]) -> Option<usize> {
        let mut depth = 0i32;
        for &i in own.iter().skip(1) {
            match self.t(i).kind {
                TokKind::LParen => depth += 1,
                TokKind::RParen => depth -= 1,
                TokKind::Word if depth == 0 && words.contains(&self.t(i).up.as_str()) => return Some(i),
                _ => {}
            }
        }
        None
    }

    fn verb(&self, st: &Statement, own: &[usize], out: &mut Out) {
        let v = own[0];
        let (keyword, new_verb, new_kw): (&[&str], &str, Option<&str>) = match &st.stmt {
            Stmt::Add {
                corresponding: false, ..
            } => (&["TO"], "SUBTRACT", Some("FROM")),
            Stmt::Subtract {
                corresponding: false,
                from,
                ..
            } if !from.is_empty() => (&["FROM"], "ADD", Some("TO")),
            Stmt::Multiply { .. } => (&["BY"], "DIVIDE", Some("INTO")),
            Stmt::Divide {
                remainder: None,
                into: true,
                ..
            } => (&["INTO"], "MULTIPLY", Some("BY")),
            Stmt::Divide {
                remainder: None,
                into: false,
                ..
            } => (&["BY"], "MULTIPLY", None),
            _ => return,
        };
        let Some(kw) = self.find(own, keyword) else { return };
        let old_verb = self.t(v).up.clone();
        if old_verb != kind(&st.stmt) {
            return;
        }
        let mut list = vec![(v, new_verb.to_string())];
        if let Some(n) = new_kw {
            list.push((kw, n.to_string()));
        }
        let end = format!("END-{old_verb}");
        for &i in own {
            if self.word(i, &end) {
                list.push((i, format!("END-{new_verb}")));
            }
        }
        let desc = match new_kw {
            Some(n) => format!("`{old_verb} .. {}` to `{new_verb} .. {n}`", self.t(kw).up),
            None => format!("`{old_verb}` to `{new_verb}`"),
        };
        out(Op::Verb, v, desc, self.edits(&list));
    }

    // ---- MOVE source -------------------------------------------------------------

    fn mov(&self, st: &Statement, own: &[usize], out: &mut Out) {
        let Stmt::Move {
            corresponding: false,
            to,
            ..
        } = &st.stmt
        else {
            return;
        };
        let Some(kw) = self.find(own, &["TO"]) else { return };
        let k = own.iter().position(|&i| i == kw).unwrap();
        if k < 2 || own[k - 1] - own[1] != k - 2 {
            return;
        }
        let source = &own[1..k];
        let s0 = self.t(source[0]);
        let zero = source.len() == 1
            && (matches!(s0.up.as_str(), "ZERO" | "ZEROS" | "ZEROES")
                || (s0.kind == TokKind::Number
                    && s0
                        .text
                        .trim_start_matches(['+', '-'])
                        .chars()
                        .all(|c| matches!(c, '0' | '.' | ','))));
        let with = if zero {
            let numeric = to.iter().map(|id| match self.cats.get(&id.name) {
                Some(Some(PicCategory::Numeric | PicCategory::NumericEdited)) => Some(true),
                Some(Some(PicCategory::Boolean)) => None,
                Some(_) => Some(false),
                None => None,
            });
            let numeric: Option<Vec<bool>> = numeric.collect();
            match numeric {
                Some(v) if !v.is_empty() && v.iter().all(|&n| n) => "1",
                Some(v) if !v.is_empty() && v.iter().all(|&n| !n) => "SPACE",
                _ => return,
            }
        } else {
            "ZERO"
        };
        out(
            Op::Move,
            source[0],
            format!("`MOVE {} TO` to `MOVE {with} TO`", self.text(source)),
            self.span(source, with),
        );
    }

    // ---- constants ------------------------------------------------------------------

    fn constant(&self, st: &Statement, own: &[usize], out: &mut Out) {
        if !matches!(
            kind(&st.stmt),
            "IF" | "EVALUATE"
                | "PERFORM"
                | "SEARCH"
                | "COMPUTE"
                | "ADD"
                | "SUBTRACT"
                | "MULTIPLY"
                | "DIVIDE"
                | "MOVE"
                | "SET"
        ) {
            return;
        }
        let mut parens: Vec<bool> = vec![]; // true: a subscript or reference modifier
        for (k, &i) in own.iter().enumerate() {
            let t = self.t(i);
            match t.kind {
                TokKind::LParen => {
                    let sub = k > 0
                        && own[k - 1] + 1 == i
                        && match self.t(own[k - 1]).kind {
                            TokKind::Word => !EXPR_WORDS.contains(&self.t(own[k - 1]).up.as_str()),
                            TokKind::RParen => true,
                            _ => false,
                        };
                    parens.push(sub);
                }
                TokKind::RParen => {
                    parens.pop();
                }
                TokKind::Number if !parens.contains(&true) => {
                    // BY 0 and division by a literal zero don't compile
                    let divisor = k > 0 && {
                        let p = self.t(own[k - 1]);
                        p.up == "/" || (p.kind == TokKind::Word && matches!(p.up.as_str(), "BY" | "INTO"))
                    };
                    for delta in [1i128, -1] {
                        if let Some(n) = bump(&t.text, delta) {
                            if divisor
                                && n.trim_start_matches(['+', '-'])
                                    .chars()
                                    .all(|c| matches!(c, '0' | '.' | ','))
                            {
                                continue;
                            }
                            out(Op::Const, i, format!("`{}` to `{n}`", t.text), self.edits(&[(i, n)]));
                        }
                    }
                }
                _ => {}
            }
        }
    }

    // ---- statement deletion -------------------------------------------------------

    fn del(&self, st: &Statement, a: usize, b: usize, out: &mut Out) {
        if !matches!(
            kind(&st.stmt),
            "MOVE"
                | "ADD"
                | "SUBTRACT"
                | "MULTIPLY"
                | "DIVIDE"
                | "COMPUTE"
                | "INITIALIZE"
                | "SET"
                | "STRING"
                | "UNSTRING"
                | "INSPECT"
                | "PERFORM"
                | "CALL"
                | "WRITE"
                | "REWRITE"
        ) {
            return;
        }
        if (a..=b).any(|i| self.t(i).pos.file != 0) || self.edit(a, "").is_none() || self.edit(b, "").is_none() {
            return;
        }
        let (s, e) = (self.t(a), self.t(b));
        let end_col = e.pos.col as usize + e.text.chars().count() - 1;
        let mut edits = vec![];
        for line in s.pos.line..=e.pos.line {
            let text = &self.src.lines[line as usize - 1];
            let len = text.chars().count();
            let code_end = self.src.limit.map_or(len, |l| len.min(l));
            let fixed = self.src.limit.is_some();
            if line != s.pos.line && fixed && matches!(text.chars().nth(6), Some('*' | '/')) {
                continue; // a comment line inside the statement
            }
            let from = if line == s.pos.line {
                s.pos.col as usize
            } else if fixed {
                8
            } else {
                1
            };
            let to = if line == e.pos.line { end_col } else { code_end };
            if to < from {
                continue;
            }
            let with = if line == s.pos.line { "CONTINUE" } else { "" };
            edits.push(Edit {
                line,
                col: from as u32,
                len: to - from + 1,
                with: with.into(),
            });
        }
        let mut shown = self.text(&(a..=b).take(6).collect::<Vec<_>>());
        if b - a >= 6 {
            shown.push_str(" ...");
        }
        out(Op::Del, a, format!("`{shown}` to `CONTINUE`"), Some(edits));
    }
}

/// A numeric literal plus `delta` units in its last digit: `40` -> `41`, `1.5` -> `1.4`.
pub fn bump(text: &str, delta: i128) -> Option<String> {
    let (sign, body) = match text.as_bytes().first()? {
        b'+' => ("+", &text[1..]),
        b'-' => ("-", &text[1..]),
        _ => ("", text),
    };
    if body.is_empty() || body.contains(['E', 'e']) {
        return None;
    }
    let sep = body.chars().find(|c| *c == '.' || *c == ',');
    let (int, frac) = match sep {
        Some(c) => body.split_once(c)?,
        None => (body, ""),
    };
    if !int.chars().chain(frac.chars()).all(|c| c.is_ascii_digit())
        || int.len() + frac.len() == 0
        || int.len() + frac.len() > 30
    {
        return None;
    }
    let digits: i128 = format!("{int}{frac}").parse().ok()?;
    let v = if sign == "-" { -digits } else { digits } + delta;
    let mag = v.unsigned_abs().to_string();
    let scale = frac.len();
    // keep leading zeros only where the literal had them (007 -> 008, 1000 -> 999)
    let int_width = if int.len() > 1 && int.starts_with('0') {
        int.len()
    } else {
        1
    };
    let padded = format!("{:0>w$}", mag, w = scale + int_width);
    let (i, f) = padded.split_at(padded.len() - scale);
    let sgn = if v < 0 {
        "-"
    } else if sign == "+" {
        "+"
    } else {
        ""
    };
    Some(match sep {
        Some(c) if scale > 0 => format!("{sgn}{i}{c}{f}"),
        Some(c) => format!("{sgn}{i}{c}"),
        None => format!("{sgn}{i}"),
    })
}

#[cfg(test)]
mod tests {
    use super::bump;

    #[test]
    fn bumps() {
        assert_eq!(bump("40", 1).unwrap(), "41");
        assert_eq!(bump("40", -1).unwrap(), "39");
        assert_eq!(bump("0", -1).unwrap(), "-1");
        assert_eq!(bump("1.5", 1).unwrap(), "1.6");
        assert_eq!(bump("1.0", -1).unwrap(), "0.9");
        assert_eq!(bump("-12.5", 1).unwrap(), "-12.4");
        assert_eq!(bump("+3", -4).unwrap(), "-1");
        assert_eq!(bump(".5", 1).unwrap(), "0.6");
        assert_eq!(bump("007", 1).unwrap(), "008");
        assert_eq!(bump("9.99", 1).unwrap(), "10.00");
        assert_eq!(bump("1000", -1).unwrap(), "999");
        assert_eq!(bump("10", -1).unwrap(), "9");
        assert_eq!(bump("1,5", 1).unwrap(), "1,6");
        assert!(bump("1.0E3", 1).is_none());
    }
}
