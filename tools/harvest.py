#!/usr/bin/env python3
"""Plant the garden: run cobmut on every bed in tools/beds.json, write garden.json.

    python3 -I tools/harvest.py --cobmut vendor/cobmut/target/release/cobmut \
        --cutlass WORK/cutlass/cutlass.py --work WORK --out site/data/garden.json

Each repo in beds.json is cloned (depth 1) into WORK, unless WORK/<name> is
already there. cobmut runs every suite of a bed against each mutant of the
program it tests, with GnuCOBOL through cutlass, and garden.json keeps every
mutant with what it changed and which test killed it, or that none did.
"""
import argparse
import datetime
import json
import os
import shutil
import subprocess
import sys
import tempfile

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))


def git(*args, cwd=None):
    return subprocess.run(["git", *args], cwd=cwd, check=True, capture_output=True, text=True).stdout.strip()


def checkout(repo, work):
    """The folder for repo, and (commit, url of a file at that commit)."""
    if repo.startswith("vendor/"):
        path = os.path.join(ROOT, repo)
        try:
            sha = git("rev-parse", "HEAD", cwd=ROOT)
        except subprocess.CalledProcessError:
            sha = ""
        return path, sha, f"https://github.com/cobolverse/mutant-garden/blob/{sha or 'main'}/{repo}/"
    path = os.path.join(work, repo.split("/")[1])
    if not os.path.isdir(path):
        git("clone", "-q", "--depth", "1", f"https://github.com/{repo}", path)
    sha = git("rev-parse", "HEAD", cwd=path)
    return path, sha, f"https://github.com/{repo}/blob/{sha}/"


def library(path, libs, work, bed):
    """GnuCOBOL finds COPY NAME OF LIB as LIB/NAME.cpy under an -I folder; cobfront
    looks for it first next to the program, where cobstd keeps str.cbl for COPY STR.
    A folder of upper-case links, named in the LIB environment variable, serves both."""
    if not libs:
        return [], {}
    top = os.path.join(work, ".lib", bed)
    shutil.rmtree(top, ignore_errors=True)
    env = {}
    for lib, folder in libs.items():
        d = os.path.join(top, lib)
        os.makedirs(d)
        for f in sorted(os.listdir(os.path.join(path, folder))):
            name, ext = os.path.splitext(f)
            if ext.lower() in (".cpy", ".cbl", ".cob"):
                os.symlink(os.path.join(path, folder, f), os.path.join(d, name.upper() + ".cpy"))
        env[lib] = d
    return ["-I", top], env


def harvest(bed, args):
    path, sha, blob = checkout(bed["repo"], args.work)
    inc, env = library(path, bed.get("library"), args.work, bed["id"])
    with tempfile.TemporaryDirectory() as tmp:
        out = os.path.join(tmp, "m.json")
        cmd = [args.cobmut, bed["suite"], "--cutlass", args.cutlass, "-q", "--json", out, *inc]
        if args.jobs:
            cmd += ["-j", str(args.jobs)]
        r = subprocess.run(cmd, cwd=path, env={**os.environ, **env}, capture_output=True, text=True)
        sys.stdout.write(r.stdout)
        sys.stderr.write(r.stderr)
        if r.returncode not in (0, 1):
            raise SystemExit(f"{bed['id']}: cobmut exited with {r.returncode}")
        with open(out) as f:
            got = json.load(f)
    beds = []
    for k, p in enumerate(got["programs"]):
        with open(os.path.join(path, p["program"]), encoding="utf-8", errors="replace") as f:
            source = f.read().rstrip("\n").split("\n")
        beds.append({
            "id": bed["id"] if k == 0 else f"{bed['id']}-{k + 1}",
            "repo": bed["repo"] if not bed["repo"].startswith("vendor/") else "cobolverse/mutant-garden",
            "commit": sha,
            "blob": blob,
            "program": p["program"],
            "suites": p["suites"],
            "about": bed.get("about", ""),
            "home": bed.get("home") or bed["repo"].split("/")[-1],
            "killed": p["killed"], "survived": p["survived"], "invalid": p["invalid"], "score": p["score"],
            "source": source,
            "mutants": [{
                "id": m["id"], "op": m["operator"], "line": m["line"], "col": m["col"],
                "lines": m["lines"], "status": m["status"], "change": m["change"],
                "before": m["before"], "after": m["after"],
                **({"killed_by": m["killed_by"], "how": m.get("how")} if m.get("killed_by") else {}),
            } for m in p["mutants"]],
        })
    return beds


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--cobmut", required=True)
    ap.add_argument("--cutlass", required=True)
    ap.add_argument("--work", required=True)
    ap.add_argument("--out", required=True)
    ap.add_argument("--beds", default=os.path.join(ROOT, "tools", "beds.json"))
    ap.add_argument("--only", help="comma-separated bed ids")
    ap.add_argument("-j", "--jobs", type=int)
    ap.add_argument("--run-url", default="")
    args = ap.parse_args()
    args.cobmut = os.path.abspath(args.cobmut)
    args.cutlass = os.path.abspath(args.cutlass)
    args.work = os.path.abspath(args.work)
    os.makedirs(args.work, exist_ok=True)
    with open(args.beds) as f:
        wanted = json.load(f)["beds"]
    if args.only:
        keep = set(args.only.split(","))
        wanted = [b for b in wanted if b["id"] in keep]
    cutlass_dir = os.path.dirname(args.cutlass)
    cobc = subprocess.run(["cobc", "--version"], capture_output=True, text=True).stdout.split("\n")[0]
    beds = []
    for b in wanted:
        print(f"== {b['id']}: {b['repo']} {b['suite']}", flush=True)
        beds += harvest(b, args)
    garden = {
        "made": datetime.datetime.now(datetime.timezone.utc).strftime("%Y-%m-%dT%H:%M:%SZ"),
        "run": args.run_url,
        "compiler": cobc,
        "cutlass": git("rev-parse", "HEAD", cwd=cutlass_dir) if os.path.isdir(os.path.join(cutlass_dir, ".git")) else "",
        "killed": sum(b["killed"] for b in beds),
        "survived": sum(b["survived"] for b in beds),
        "invalid": sum(b["invalid"] for b in beds),
        "beds": beds,
    }
    k, s = garden["killed"], garden["survived"]
    garden["score"] = round(100 * k / (k + s), 2) if k + s else None
    os.makedirs(os.path.dirname(os.path.abspath(args.out)), exist_ok=True)
    with open(args.out, "w") as f:
        json.dump(garden, f, separators=(",", ":"))
    print(f"\n{k + s + garden['invalid']} plants in {len(beds)} beds: {k} wilted (killed), {s} in bloom (survived), "
          f"{garden['invalid']} stones (invalid). Mutation score {garden['score']}%.")
    for b in beds:
        print(f"  {b['id']:<8} {b['program']:<28} {b['killed']:>4} killed {b['survived']:>4} survived  {b['score']}%")


if __name__ == "__main__":
    main()
