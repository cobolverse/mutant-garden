# Mutant Garden

[cobmut](vendor/cobmut)'s mutation testing results as a garden. cobmut puts
one small bug at a time into a COBOL program (a `>=` turned into `>`, an ADD
into a SUBTRACT, a statement dropped) and runs the program's
[cutlass](https://github.com/cobolverse/cutlass) tests against it. Each of
those bugs is a plant here:

- **Wilted:** a test caught the bug. Brown with its petals on the ground when
  a test failed, frosted when the bug made the program hang until it timed
  out, scorched when it crashed.
- **In bloom:** every test still passed. The flower's colour is the kind of
  change cobmut made; each one is a test nobody has written yet.
- **A stone:** the mutant didn't compile (none do, at the moment).

Point at a plant to see what it is. Click it for the change, the test that
killed it or that none did, and the line in the source, with a link to it on
GitHub at the commit that was tested.

The soil, the plants, the flowers and the pollen are COBOL, in
[`site/cob/`](site/cob), compiled to shaders as the page loads by
[cobgl](https://github.com/cobolverse/cobgl). `app.js` only decides where each
plant grows and what to say about it.

## What grows here

[`tools/beds.json`](tools/beds.json) lists the beds, one for each program that
has cutlass tests in cobolverse:

| Bed | Program | Suites |
|---|---|---|
| payroll | cutlass `examples/payroll.cbl` | `examples/payroll.cut`, `payroll-mocks.cut` |
| invoice | cobcov `examples/invoice.cbl` | `examples/invoice.cut` |
| str | cobstd `src/str.cbl` | `tests/str-internals.cut` |
| date | cobstd `src/date.cbl` | `tests/date-internals.cut` |
| bank | cobmut `examples/bank.cbl` | `examples/bank.cut` |
| grades | cobmut `examples/grades.cob` | `examples/grades.cut` |

Each repository is tested at the head of its default branch when CI runs.
`site/data/garden.json` is a snapshot from one such run, for working on the
page locally.

## How it's made

1. **Harvest** ([`tools/harvest.py`](tools/harvest.py)): clone each bed's
   repository, run cobmut on its suites with GnuCOBOL, and write every mutant
   (what changed, where, killed or not, and by which test) with the program's
   source to `garden.json`.
2. **Build** ([`tools/build-site.sh`](tools/build-site.sh)): `site/`, the
   harvest, and cobgl's `src/` at the commit in `tools/cobgl.rev`.
3. **Check** ([`tools/check.mjs`](tools/check.mjs)): every program in
   `site/cob/` compiles with that cobgl, and the data adds up.
4. **Look** ([`tools/look.mjs`](tools/look.mjs)): Chrome opens the page with
   WebGL on the CPU. It reads the picture back to see that survivors have a
   flower where the data says they grow and killed plants don't, points at a
   plant and clicks it, and keeps a picture of each step as the `look`
   artifact.

CI ([`.github/workflows/garden.yml`](.github/workflows/garden.yml)) does all
four on every push and pull request, and every Monday.

To work on it locally (GnuCOBOL, Rust and Node 20 or later):

```sh
cargo build --release --manifest-path vendor/cobmut/Cargo.toml
git clone https://github.com/cobolverse/cutlass ../work/cutlass
python3 -I tools/harvest.py --cobmut vendor/cobmut/target/release/cobmut \
    --cutlass ../work/cutlass/cutlass.py --work ../work --out site/data/garden.json
tools/build-site.sh _site && npx serve _site
```

## Publishing

Nothing is published yet. To publish: make the repository public (or use a
plan that serves Pages from private ones), turn Pages on with "GitHub
Actions" as the source, and set the repository variable `PUBLISH` to `true`.
The next run on `main` then deploys the page.

## Notes

- cobmut has no repository of its own yet, so a copy lives in
  [`vendor/cobmut`](vendor).
- cobstd's programs say `COPY STR OF COBSTD`. cobfront looks for `STR` next to
  the program before it looks in a `COBSTD` folder, and finds `src/str.cbl`
  itself. The harvest works round it by naming a folder of copybooks in the
  `COBSTD` environment variable, which cobfront checks first.
- The garden has room for 2,048 plants and 16 beds (`OCCURS` in the COBOL).
