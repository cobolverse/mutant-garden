//! Text edits on the original source, keeping its layout.
//!
//! Mutants are made by changing the program's own text at the positions cobfront
//! reports, not by reprinting the AST, so line numbers, comments, copybooks and
//! the sequence area stay as they were. In fixed format a longer replacement can
//! push a line past column 72; the line is then split at the edit, which is
//! always between tokens, and the rest continues in Area B on a new line.

/// Replace `len` characters at `line`:`col` (both 1-based) with `with`.
#[derive(Debug, Clone, PartialEq)]
pub struct Edit {
    pub line: u32,
    pub col: u32,
    pub len: usize,
    pub with: String,
}

/// The result of applying edits: the whole new text, and the changed region
/// (original lines `first..=last`, now `lines`) for the report.
#[derive(Debug, Clone)]
pub struct Applied {
    pub text: Vec<String>,
    pub first: usize,
    pub last: usize,
    pub before: Vec<String>,
    pub after: Vec<String>,
}

/// `limit` is the last column of program text: 72 for fixed format, None for
/// free and variable format.
pub fn apply(lines: &[String], limit: Option<usize>, edits: &[Edit]) -> Option<Applied> {
    if edits.is_empty() {
        return None;
    }
    let mut by_line: std::collections::BTreeMap<u32, Vec<&Edit>> = Default::default();
    for e in edits {
        if e.line == 0 || e.col == 0 || e.line as usize > lines.len() {
            return None;
        }
        by_line.entry(e.line).or_default().push(e);
    }
    let first = *by_line.keys().next().unwrap() as usize;
    let last = *by_line.keys().last().unwrap() as usize;
    let mut out: Vec<String> = lines[..first - 1].to_vec();
    let mut after = vec![];
    for n in first..=last {
        let orig = &lines[n - 1];
        let Some(es) = by_line.get(&(n as u32)) else {
            out.push(orig.clone());
            after.push(orig.clone());
            continue;
        };
        let mut new = edit_line(orig, limit, es)?;
        // a line an edit emptied (the rest of a deleted statement) goes away
        if n != first && new.len() == 1 && is_blank(&new[0], limit) && !is_blank(orig, limit) {
            new.clear();
        }
        after.extend(new.iter().cloned());
        out.extend(new);
    }
    out.extend(lines[last..].iter().cloned());
    Some(Applied {
        text: out,
        first,
        last,
        before: lines[first - 1..last].to_vec(),
        after,
    })
}

fn edit_line(orig: &str, limit: Option<usize>, edits: &[&Edit]) -> Option<Vec<String>> {
    let chars: Vec<char> = orig.chars().collect();
    let (mut head, suffix): (Vec<char>, Vec<char>) = match limit {
        Some(l) if chars.len() > l => (chars[..l].to_vec(), chars[l..].to_vec()),
        _ => (chars.clone(), vec![]),
    };
    let mut es: Vec<&&Edit> = edits.iter().collect();
    es.sort_by_key(|e| std::cmp::Reverse(e.col));
    // edits must not overlap
    for w in es.windows(2) {
        if (w[1].col as usize - 1) + w[1].len > w[0].col as usize - 1 {
            return None;
        }
    }
    let leftmost = es.last().unwrap().col as usize - 1;
    if let Some(l) = limit {
        // never touch the sequence/indicator area, never reach past column 72
        if leftmost < 7 || es.iter().any(|e| e.col as usize - 1 + e.len > l) {
            return None;
        }
    }
    for e in &es {
        let s = e.col as usize - 1;
        if s + e.len > head.len() {
            return None;
        }
        head.splice(s..s + e.len, e.with.chars());
    }
    let fits = |h: &[char]| limit.is_none_or(|l| trim_end(h).len() <= l);
    let join = |h: &[char]| -> String {
        let mut h: Vec<char> = trim_end(h).to_vec();
        if !suffix.is_empty() {
            if let Some(l) = limit {
                h.resize(l, ' ');
            }
            h.extend(&suffix);
        }
        h.into_iter().collect()
    };
    if fits(&head) {
        return Some(vec![join(&head)]);
    }
    // fixed format, too long: split at the leftmost edit and continue in Area B
    let (a, b) = head.split_at(leftmost);
    if trim_end(a).len() <= 7 {
        return None;
    }
    let rest: String = b.iter().collect::<String>().trim_start().to_string();
    let second: Vec<char> = format!("{:11}{}", "", rest).chars().collect();
    if !fits(&second) {
        return None;
    }
    Some(vec![join(a), trim_end(&second).iter().collect()])
}

/// No program text: blank, or (fixed format) only a sequence number.
fn is_blank(line: &str, limit: Option<usize>) -> bool {
    match limit {
        Some(_) => line.chars().skip(6).all(|c| c == ' '),
        None => line.trim().is_empty(),
    }
}

fn trim_end(h: &[char]) -> &[char] {
    let mut n = h.len();
    while n > 0 && h[n - 1] == ' ' {
        n -= 1;
    }
    &h[..n]
}

#[cfg(test)]
mod tests {
    use super::*;

    fn l(s: &str) -> Vec<String> {
        s.lines().map(String::from).collect()
    }

    #[test]
    fn replaces_in_place() {
        let src = l("           IF WS-HOURS > 40\n               MOVE 1 TO X");
        let a = apply(
            &src,
            Some(72),
            &[Edit {
                line: 1,
                col: 24,
                len: 1,
                with: ">=".into(),
            }],
        )
        .unwrap();
        assert_eq!(a.text[0], "           IF WS-HOURS >= 40");
        assert_eq!(a.text[1], src[1]);
        assert_eq!((a.first, a.last), (1, 1));
    }

    #[test]
    fn keeps_sequence_area() {
        let mut line = format!("{:11}IF A > B", "");
        line = format!("{line:72}SEQ00010");
        let a = apply(
            &[line],
            Some(72),
            &[Edit {
                line: 1,
                col: 17,
                len: 1,
                with: "<=".into(),
            }],
        )
        .unwrap();
        assert_eq!(a.text[0].len(), 80);
        assert!(a.text[0].starts_with("           IF A <= B "));
        assert!(a.text[0].ends_with("SEQ00010"));
    }

    #[test]
    fn splits_a_long_line() {
        let line = format!("{:11}IF {} > 1", "", "A".repeat(54));
        assert_eq!(line.len(), 72);
        let col = line.find('>').unwrap() as u32 + 1;
        let a = apply(
            &[line],
            Some(72),
            &[Edit {
                line: 1,
                col,
                len: 1,
                with: ">=".into(),
            }],
        )
        .unwrap();
        assert_eq!(a.text.len(), 2);
        assert_eq!(a.text[1], "           >= 1");
        assert!(a.text[0].ends_with('A'));
    }

    #[test]
    fn emptied_lines_go_away() {
        let src = l("           MOVE A\n               TO B\n           DISPLAY B");
        let a = apply(
            &src,
            Some(72),
            &[
                Edit {
                    line: 1,
                    col: 12,
                    len: 6,
                    with: "CONTINUE".into(),
                },
                Edit {
                    line: 2,
                    col: 8,
                    len: 12,
                    with: String::new(),
                },
            ],
        )
        .unwrap();
        assert_eq!(
            a.text,
            vec!["           CONTINUE".to_string(), "           DISPLAY B".to_string()]
        );
        assert_eq!(a.after.len(), 1);
    }

    #[test]
    fn free_format_has_no_limit() {
        let line = format!("IF {} > 1", "A".repeat(100));
        let col = line.find('>').unwrap() as u32 + 1;
        let a = apply(
            &[line],
            None,
            &[Edit {
                line: 1,
                col,
                len: 1,
                with: ">=".into(),
            }],
        )
        .unwrap();
        assert_eq!(a.text.len(), 1);
    }

    #[test]
    fn several_edits_on_one_line() {
        let src = l("           ADD A TO B");
        let a = apply(
            &src,
            Some(72),
            &[
                Edit {
                    line: 1,
                    col: 12,
                    len: 3,
                    with: "SUBTRACT".into(),
                },
                Edit {
                    line: 1,
                    col: 18,
                    len: 2,
                    with: "FROM".into(),
                },
            ],
        )
        .unwrap();
        assert_eq!(a.text[0], "           SUBTRACT A FROM B");
    }
}
