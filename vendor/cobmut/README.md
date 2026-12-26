# cobmut

**Mutation testing for COBOL.** cobmut puts one small bug at a time into a COBOL
program, runs your [cutlass](https://github.com/iladin/cutlass) suites against
it, and tells you which bugs your tests let through.

Coverage says a line ran. A mutation score says your tests would notice if it
were wrong.

```console
$ cobmut examples/bank.cut --cutlass ../cutlass/cutlass.py -q
examples/bank.cbl  (examples/bank.cut)
  75 mutants: 35 killed, 40 survived, 0 invalid
  mutation score: 46.7% (35 of 75 killed)

  Survived (the tests pass with this bug in place):
  ...
  #10   examples/bank.cbl:29:12  del   `MOVE 0 TO WS-FEE` to `CONTINUE`
         -            MOVE 0 TO WS-FEE
         +            CONTINUE
  #14   examples/bank.cbl:30:28  ror   `GREATER THAN OR EQUAL TO` to `>`
         -            IF WS-AMOUNT IS GREATER THAN OR EQUAL TO 500
         +            IF WS-AMOUNT IS > 500
  #16   examples/bank.cbl:30:53  const `500` to `501`
         -            IF WS-AMOUNT IS GREATER THAN OR EQUAL TO 500
         +            IF WS-AMOUNT IS GREATER THAN OR EQUAL TO 501
  ...
```

Each survivor is a test you haven't written yet. `#14` and `#16` say no test
withdraws exactly 500; `#10` says no test runs a small withdrawal after a large
one, so nothing checks that the fee is reset.

## How it works

1. **Read the program with [cobfront](https://github.com/iladin/cobfront)**, the
   shared COBOL parser. It gives every statement with where it starts and ends,
   and every token with its line and column, after COPY and REPLACE.
2. **Make mutants.** Each operator looks at one statement's own tokens (not
   those of statements nested in it) and makes one small change.
3. **Edit the original text**, not a reprint of the AST. Line numbers, comments,
   copybooks and the sequence area stay as they were, so the diff is one or two
   lines. In fixed format a longer replacement that would pass column 72 splits
   the line at the edit, between tokens. An edit is made only where the source
   really has the token cobfront reports, so text that came from `REPLACE` or
   `COPY ... REPLACING` is left alone, and statements inside copybooks are not
   mutated.
4. **Check each mutant still parses** with cobfront; one that doesn't is
   *invalid* and never compiled.
5. **Run the suites.** The mutant is written next to the program (a short
   hidden name, `.cm123-45.cbl`, so COPY and relative file names behave as they
   do for the original) and cutlass runs every suite against it with
   `--program`. Mutants run in parallel, each with its own file.
6. **Score.** A mutant is *killed* when any test fails, errors or times out (an
   infinite loop is a caught bug), *survived* when every test passes, and
   *invalid* when it doesn't compile. The mutation score is killed out of
   killed + survived.

Before any mutant runs, the suites must pass on the program as it is.

## Operators

| `--ops` | What it changes | Example |
|---|---|---|
| `ror` | Relational operator: the boundary and the negation | `>` to `>=` and `<=`; `=` to `<>`; `NOT >` to `<` and `>`; `GREATER THAN OR EQUAL TO` to `>` and `<` |
| `lcr` | Logical connector | `AND` to `OR`, `OR` to `AND` |
| `neg` | IF condition negated | `IF A > B` to `IF NOT (A > B)` |
| `aor` | Arithmetic operator in COMPUTE and conditions | `+` to `-`, `*` to `/` and back |
| `verb` | Arithmetic verb, with its scope terminator | `ADD A TO B` to `SUBTRACT A FROM B` (`END-ADD` to `END-SUBTRACT`); `MULTIPLY A BY B` to `DIVIDE A INTO B` |
| `move` | MOVE source | `MOVE X TO Y` to `MOVE ZERO TO Y`; a zero source becomes `1` for a numeric target and `SPACE` for an alphanumeric one |
| `const` | Numeric literal, one unit in its last digit | `40` to `41` and `39`; `1.50` to `1.51` and `1.49` |
| `del` | Statement replaced by `CONTINUE` | MOVE, arithmetic, COMPUTE, INITIALIZE, SET, STRING, UNSTRING, INSPECT, PERFORM, CALL, WRITE, REWRITE |

Some care goes into making mutants that compile, because a mutant that doesn't
compile costs a compile and says nothing:

- `COMPUTE X = ...`'s `=` is an assignment, not a relation; `SEARCH ALL` keeps
  its `=` and `AND`; `GREATER OR EQUAL` is one relation, not an `OR`.
- Numbers inside subscripts and reference modifiers are left alone, and a
  divisor or `BY` step never becomes zero.
- `MOVE` picks a value that fits the target's PICTURE or USAGE, looked up in the
  program that contains the statement (nested programs included).
- A MOVE of `0` never becomes `MOVE ZERO`: that's the same program.

`tools/compile-mutants.sh` compiles every mutant of a set of programs with
`cobc -fsyntax-only`. Over 106 programs from cobol2rust, cobolc, cobfront and
cutlass (5,146 mutants) every mutant compiles; CI keeps it under 5 per thousand.

## Usage

```
cobmut [options] SUITE.cut|DIR ... [-- CUTLASS-ARGS]

  -c, --compiler NAME     cutlass compiler: gnucobol (default), gcobol, cobol2rust, ferrobol, custom
  --cutlass PATH          cutlass.py (default: $CUTLASS, then cutlass or cutlass.py on PATH)
  --program FILE          mutate this program (default: each suite's PROGRAM)
  -I, --include DIR       copybook directory (passed to cutlass too)
  --ext PRESET            cobfront extensions for reading the program: ferrobol, cobol2rust, all
  --ops LIST              operators to use, comma-separated (default: all); --ops help lists them
  --lines A-B[,C-D...]    only mutate statements starting on these lines
  -j, --jobs N            mutants run in parallel (default: number of CPUs)
  --timeout SECONDS       per compile or run (default: 5x the clean run, at least 10)
  --list                  list the mutants with their diffs and stop
  --emit ID               print mutant ID's whole source and stop
  --emit-dir DIR          write every mutant to DIR/<program>.<id>.<ext> and stop
  --json FILE             write the results as JSON
  --markdown FILE         write a Markdown summary (for $GITHUB_STEP_SUMMARY)
  --fail-under PERCENT    exit 1 when the mutation score is below PERCENT
  -v, --verbose           also list killed and invalid mutants, with the test that killed each
  -q, --quiet             no progress lines
```

Suites are grouped by the program they test (their `PROGRAM "file"`), and every
suite of a group runs against each of that program's mutants: a bug one suite
misses, another may catch. A directory means every `.cut` file under it.

Anything after `--` goes to cutlass, so other compilers work the way they do
there:

```sh
cobmut tests/ -c cobol2rust -- --cobol2rust ../cobol2rust/cobol2rust.py
```

`--list` and `--emit` need no compiler and no cutlass; with `--program` they
need no suite either (`cobmut --list --program prog.cbl`).

Exit status: 0 when done (and the score meets `--fail-under`), 1 below
`--fail-under`, 2 for a usage error or a suite that fails on the unmutated program.

### In CI

```yaml
- run: cobmut tests/ --cutlass cutlass.py -q --markdown "$GITHUB_STEP_SUMMARY" --fail-under 80
```

## Building

```sh
cargo install --git https://github.com/iladin/cobmut
```

One dependency, cobfront, through cargo with no default features. Running
mutants needs Python 3 for cutlass and a COBOL compiler (GnuCOBOL by default).

## Tests

- `cargo test`: the edit engine, literal arithmetic, and the mutants made of the
  examples (no compiler needed).
- `tests/e2e.sh`: runs the examples with GnuCOBOL and cutlass and compares which
  mutants are killed with `tests/expected/`.
- `tools/compile-mutants.sh`: every mutant of a corpus must compile.

## What's next

- **Skip mutants on lines no test reaches**, using coverage from
  [cobcov](https://github.com/iladin/cobcov): they survive for certain, and the
  run is faster without them.
- Mutants in copybooks, with the copybook written next to the mutant.

## License

MIT
