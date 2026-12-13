"""The value tables measured again (value model lane VM3, docs/design/value-model.md, topic 7).

The Value check workflow (.github/workflows/value-check.yml) calls this between
its jobs. Each night it plays the first games of the measure at every level
(`fit_check worth-prints`) and the flaws' and tools' situations
(`fit_check worth-situations`), compares them with the prints the tables were
measured on (crates/afm-engine/data/value/measured.csv) and measures again only
the levels whose games or measure changed. The new levels' tables are merged
into the old ones, checked, and the night's entry is written at the top of
docs/value-tables-log.md: what moved, past its noise, since the last tables.

Usage: python3 tools/value/nightly.py <command> ...
  candidates <want>                      the levels to print, "fbs 151" a line
  changed <data> <prints> <sit> <want>   which levels to measure: "levels=<json>"
                                         for GITHUB_OUTPUT; writes <prints>/prints.csv
  plan <levels json> [scale] [parts]     the machines' matrices for GITHUB_OUTPUT
  merge <old data> <new data> <reads> <prints.csv> <out data>
                                         the new levels' tables into the old ones
  check <data> [strict]                  whole, and as sure as agreed
  changes <old data> <new data> <log>    what moved, at the top of the log

<want> is "changed" (the nightly's way: every level printed, the changed ones
measured), "none" (every level printed, none measured) or a list such as
"fbs,nfl" (those printed and measured). AFM_WATCH ("NFL CB1 Press; FBS QB1
Composure") names rows the log shows whether they moved or not.
"""
import csv
import datetime
import hashlib
import json
import math
import os
import subprocess
import sys

LEVELS = ["fbs", "fcs", "nfl", "hs"]
NAME = {"fbs": "FBS", "fcs": "FCS", "nfl": "NFL", "hs": "HS"}
KEY = {v: k for k, v in NAME.items()}
WORDS = {"FBS": "FBS", "FCS": "FCS", "NFL": "the NFL", "HS": "high school"}
# The full tables' games, machines and seeds (lane VM1, confirmed by Cain
# 2026-12-07); the second tests play on the seed plus SECOND.
GAMES = {"fbs": 1_200_000, "fcs": 1_000_000, "nfl": 1_000_000, "hs": 640_000}
SHARDS = {"fbs": 5, "fcs": 4, "nfl": 4, "hs": 3}
SEED = {"fbs": 151, "fcs": 151, "nfl": 161, "hs": 151}
SECOND = 500
# The prints' games (fit::tables::PRINT_GAMES) and the situations' (VM1's).
PRINT_GAMES = 4000
SIT_GAMES = 4000
# How sure a table must be (Cain 2026-12-07): a job above the next man up to
# 0.1 points a game, a rating's 10 points to 0.02. A night lands its tables
# when no reading is more than GROSS times its target.
MAN_TARGET = 0.1
MOVE_TARGET = 0.02
GROSS = 1.5
TABLES = ["inputs", "systems", "men", "men_systems", "crafts", "second", "engine_reads"]
# Every level measured has rows in these.
WHOLE = ["inputs", "men", "crafts"]
MEASURED = ["level", "engine", "measured", "games", "seed", "second_seed", "run",
            "print_games", "setup", "rows", "situations"]
MEASURED_HEAD = ("# The value tables' measure, level by level (lanes VM1 and VM3, docs/design/value-model.md): "
                 "the engine each level was measured on, its games and seeds, the GitHub run, and the prints the "
                 "nightly compares (fit_check worth-prints and worth-situations, 4,000 games each)")
# Where a change to the games can come from, for the log's list of commits:
# the engine without the world (its own pass reads only the systems), its
# data without the tables, and the measure.
GAME_PATHS = [["crates/afm-engine/src", ":!crates/afm-engine/src/world", ":!crates/afm-engine/src/tests",
               "crates/afm-engine/data", ":!crates/afm-engine/data/value", "crates/afm-tools/src/fit",
               "crates/afm-tools/src/ab.rs"], ["crates/afm-engine/src/world/systems.rs"]]
JOB_BAR = 3.0
INPUT_BAR = 4.0
LOG_HEAD = """# The value tables, measured again

Each night the engine changed, the Value check workflow measures the value tables again at every level whose games changed (lane VM3, `docs/design/value-model.md`, topic 7) and lands them on main for the next app build. This page is its log, newest first: which levels were measured again, on which engine, and what moved past its noise since the last tables. The tables are in `crates/afm-engine/data/value/` (`measured.csv` says which engine each level is on); how they are read is `docs/value-tables.md`. Nothing in the world reads them yet (step 2); the player page's Attributes tab shows them (step 6), as exact numbers only under the sandbox's truth switch.
"""


def die(msg):
    print(msg, file=sys.stderr)
    sys.exit(1)


def summary(text):
    """Markdown for the run's page (GitHub's step summary), else stderr."""
    path = os.environ.get("GITHUB_STEP_SUMMARY")
    if path:
        with open(path, "a") as f:
            f.write(text + "\n")
    else:
        print(text, file=sys.stderr)


def want_levels(want):
    """(levels printed, levels measured whatever the prints say, measure the changed ones)."""
    w = (want or "changed").strip().lower()
    if w in ("", "changed"):
        return LEVELS, [], True
    if w == "none":
        return LEVELS, [], False
    got = [x.strip() for x in w.split(",") if x.strip()]
    bad = [x for x in got if x not in LEVELS]
    if bad:
        die(f"no level {', '.join(bad)}: the levels are {', '.join(LEVELS)}")
    order = [x for x in LEVELS if x in got]
    return order, order, False


# ------------------------------------------------------------------ files

def read_table(path):
    """(comment line, header, rows as lists); rows keep their text."""
    with open(path, newline="") as f:
        lines = f.read().splitlines()
    comment = lines[0] if lines and lines[0].startswith("#") else ""
    body = lines[1:] if comment else lines
    body = [b for b in body if b.strip()]
    if not body:
        return comment, [], []
    rows = list(csv.reader(body))
    return comment, rows[0], rows[1:]


def raw_lines(path):
    """A table's header and rows as written, its first comment line left out."""
    if not os.path.exists(path):
        return []
    with open(path) as f:
        lines = [l for l in f.read().splitlines() if l.strip()]
    return lines[1:] if lines and lines[0].startswith("#") else lines


def dict_rows(path):
    _, head, rows = read_table(path)
    return [dict(zip(head, r)) for r in rows]


def read_measured(data):
    p = os.path.join(data, "measured.csv")
    if not os.path.exists(p):
        return {}
    return {r["level"]: r for r in dict_rows(p)}


def write_measured(data, rows):
    p = os.path.join(data, "measured.csv")
    with open(p, "w", newline="") as f:
        f.write(MEASURED_HEAD + "\n")
        w = csv.writer(f, lineterminator="\n")
        w.writerow(MEASURED)
        for lv in LEVELS:
            r = rows.get(NAME[lv])
            if r:
                w.writerow([r.get(k, "") for k in MEASURED])


def file_print(path):
    with open(path, "rb") as f:
        return hashlib.sha256(f.read()).hexdigest()[:16]


def short(sha):
    return (sha or "")[:7]


def tables_head(measured):
    parts = []
    for lv in LEVELS:
        r = measured.get(NAME[lv])
        if not r:
            continue
        sec = f" (second tests seed {r['second_seed']})" if r.get("second_seed") else ""
        parts.append(f"{NAME[lv]} engine {r['engine']}, measured {r['measured']}, "
                     f"{r['games']} games seed {r['seed']}{sec}")
    return "# Value model tables (lanes VM1 and VM3, docs/design/value-model.md): " + "; ".join(parts)


# ------------------------------------------------------------------ the prints

def cmd_candidates(args):
    printed, _, _ = want_levels(args[0] if args else "changed")
    for lv in printed:
        print(lv, SEED[lv])


def cmd_changed(args):
    if len(args) < 4:
        die("usage: changed <data> <prints> <sit> <want>")
    data, prints, sit, want = args[:4]
    printed, measure, by_print = want_levels(want)
    old = read_measured(data)
    rows, todo, lines = [], [], []
    lines.append("### What the tables were measured on, and the games now\n")
    lines.append("| Level | Tables' engine | Setup | First games | Situations | Measure again |")
    lines.append("| --- | --- | --- | --- | --- | --- |")
    for lv in printed:
        pj = os.path.join(prints, lv, "prints.json")
        sp = os.path.join(sit, f"situations-{lv}", "situations.csv")
        if not os.path.exists(pj) or not os.path.exists(sp):
            die(f"{NAME[lv]}: no prints ({pj}) or situations ({sp})")
        with open(pj) as f:
            p = json.load(f)
        now = {"print_games": str(p["games"]), "setup": p["setup"], "rows": p["rows"], "situations": file_print(sp)}
        rows.append({"level": NAME[lv], **now})
        was = old.get(NAME[lv])
        if was is None:
            why = ["no tables measured with prints"]
        else:
            why = []
            if str(was.get("print_games")) != now["print_games"]:
                why.append(f"prints of {was.get('print_games')} games, now {now['print_games']}")
            for k, words in (("setup", "the setup"), ("rows", "the games"), ("situations", "the situations")):
                if was.get(k) != now[k]:
                    why.append(words)
        changed = bool(why)
        go = lv in measure or (by_print and changed)
        if go:
            todo.append(lv)

        def mark(k):
            if was is None:
                return now[k]
            return "same" if was.get(k) == now[k] else f"**changed** ({was.get(k)} to {now[k]})"
        lines.append(f"| {NAME[lv]} | {short(was['engine']) if was else 'none'} | {mark('setup')} | {mark('rows')} "
                     f"| {mark('situations')} | {'yes' if go else 'no'}{': ' + ', '.join(why) if changed else ''} |")
    with open(os.path.join(prints, "prints.csv"), "w", newline="") as f:
        w = csv.DictWriter(f, fieldnames=["level", "print_games", "setup", "rows", "situations"], lineterminator="\n")
        w.writeheader()
        w.writerows(rows)
    if not todo:
        lines.append("\nNothing to measure: the tables still hold on this engine.")
    summary("\n".join(lines))
    print("levels=" + json.dumps(todo))


def cmd_plan(args):
    levels = json.loads(args[0]) if args and args[0] else []
    scale = float(args[1]) if len(args) > 1 and args[1] else 1.0
    parts = max(1, int(args[2])) if len(args) > 2 and args[2] else 6
    inc, sec = [], []
    for lv in levels:
        g = max(2, int(round(GAMES[lv] * scale / 2)) * 2)
        n = max(1, min(SHARDS[lv], round(SHARDS[lv] * scale)))
        inc += [{"level": lv, "games": g, "seed": SEED[lv], "shard": s, "shards": n} for s in range(n)]
        sec += [{"level": lv, "part": p, "parts": parts, "seed2": SEED[lv] + SECOND} for p in range(parts)]
    # A matrix may not be empty, even on a job that is skipped.
    none = [{"level": "none"}]
    print("shards=" + json.dumps({"include": inc or none}))
    print("levels=" + json.dumps(levels or ["none"]))
    print("seconds=" + json.dumps({"include": sec or none}))
    print("any=" + ("yes" if levels else "no"))


# ------------------------------------------------------------------ the merge

def cmd_merge(args):
    if len(args) < 5:
        die("usage: merge <old data> <new data> <reads> <prints.csv> <out data>")
    old, new, reads, prints_csv, out = args[:5]
    sums = {}
    for d in sorted(os.listdir(reads)):
        p = os.path.join(reads, d, "summary.json")
        if os.path.exists(p):
            with open(p) as f:
                s = json.load(f)
            sums[s["level"]] = s
    if not sums:
        die(f"no level's summary in {reads}")
    prints = {r["level"]: r for r in dict_rows(prints_csv)} if os.path.exists(prints_csv) else {}
    measured = read_measured(old)
    date = os.environ.get("AFM_DATE") or datetime.date.today().isoformat()
    run = os.environ.get("GITHUB_RUN_ID", "")
    for name, s in sums.items():
        pr = prints.get(name, {})
        measured[name] = {
            "level": name,
            "engine": s.get("engine_commit", ""),
            "measured": date,
            "games": str(s.get("games", "")),
            "seed": str(s.get("seed", "")),
            "second_seed": str(s.get("second_seed", "") or ""),
            "run": run,
            "print_games": pr.get("print_games", ""),
            "setup": pr.get("setup", ""),
            "rows": pr.get("rows", ""),
            "situations": pr.get("situations", ""),
        }
    os.makedirs(out, exist_ok=True)
    head = tables_head(measured)
    for t in TABLES:
        # Rows stay as written (only their level is read), so a level that
        # was not measured again keeps every byte.
        ol, nl = raw_lines(os.path.join(old, f"{t}.csv")), raw_lines(os.path.join(new, f"{t}.csv"))
        oh, orows = (ol[0], ol[1:]) if ol else ("", [])
        nh, nrows = (nl[0], nl[1:]) if nl else ("", [])
        kept = [r for r in orows if r.split(",", 1)[0] not in sums]
        if nh and oh and nh != oh and kept:
            die(f"{t}.csv's columns changed ({oh} to {nh}): measure every level again")
        header = nh or oh
        if not header:
            continue
        by = {}
        for r in kept + [r for r in nrows if r.split(",", 1)[0] in sums]:
            by.setdefault(r.split(",", 1)[0], []).append(r)
        with open(os.path.join(out, f"{t}.csv"), "w") as f:
            f.write(head + "\n" + header + "\n")
            for lv in LEVELS:
                for r in by.get(NAME[lv], []):
                    f.write(r + "\n")
    write_measured(out, measured)
    print("merged " + ", ".join(sorted(sums)) + f" into {out}", file=sys.stderr)


# ------------------------------------------------------------------ the check

def num(x):
    try:
        v = float(x)
    except (TypeError, ValueError):
        return None
    return v if math.isfinite(v) else None


def check(data):
    """(errors, misses, gross misses, notes): what is broken, what is less sure than agreed."""
    errors, misses, gross = [], [], []
    measured = read_measured(data)
    if not measured:
        errors.append("measured.csv is missing or empty")
    for name, r in measured.items():
        if name not in KEY:
            errors.append(f"measured.csv: no level {name}")
        if len(r.get("engine", "")) != 40:
            errors.append(f"measured.csv: {name} names no engine commit")
        for k in ("games", "seed"):
            if not (r.get(k, "").isdigit() and int(r[k]) > 0):
                errors.append(f"measured.csv: {name} has no {k}")
    tables = {}
    for t in TABLES:
        p = os.path.join(data, f"{t}.csv")
        if not os.path.exists(p):
            errors.append(f"{t}.csv is missing")
            continue
        comment, head, rows = read_table(p)
        if not comment.startswith("# Value model tables"):
            errors.append(f"{t}.csv opens with no line naming its engine")
        if not head or head[0] != "level":
            errors.append(f"{t}.csv has no level column")
            continue
        for i, r in enumerate(rows):
            if len(r) != len(head):
                errors.append(f"{t}.csv row {i + 2} has {len(r)} fields, the header {len(head)}")
                break
        tables[t] = [dict(zip(head, r)) for r in rows]
        have = {r["level"] for r in tables[t]}
        for name in measured:
            if engine_named(comment, name, measured[name]) is False:
                errors.append(f"{t}.csv's first line doesn't name {name}'s engine {short(measured[name]['engine'])}")
        if t in WHOLE:
            for name in measured:
                if name not in have:
                    errors.append(f"{t}.csv has no {name} rows")
        for lv in have - set(measured):
            errors.append(f"{t}.csv has {lv} rows that measured.csv doesn't name")
    men = tables.get("men", [])
    for r in men:
        for k in ("worth", "noise", "worth_above_backup", "backup_noise"):
            if num(r.get(k)) is None:
                errors.append(f"men.csv: {r['level']} {r.get('role')} {k} is not a number")
        n = num(r.get("backup_noise"))
        if n is not None and n > MAN_TARGET + 5e-4:
            line = f"{WORDS[r['level']]}'s {r['role']} above the next man up: ±{n:.3f} (target ±{MAN_TARGET})"
            (gross if n > GROSS * MAN_TARGET else misses).append(line)
    for name in measured:
        k = sum(1 for r in men if r["level"] == name)
        if k and k != 24:
            errors.append(f"men.csv: {name} has {k} jobs, not 24")
    worst = {}
    for r in tables.get("inputs", []):
        for k in ("slope", "noise", "worth", "worth_noise"):
            if num(r.get(k)) is None:
                errors.append(f"inputs.csv: {r['level']} {r.get('role')} {r.get('input')} {k} is not a number")
                break
        if r.get("kind") != "rating":
            continue
        n = num(r.get("noise"))
        if n is None:
            continue
        if n * 10 > worst.get(r["level"], (0, ""))[0]:
            worst[r["level"]] = (n * 10, f"{r['role']} {r['input']}")
    for lv, (n, what) in worst.items():
        if n > MOVE_TARGET + 5e-5:
            line = f"{WORDS[lv]}'s ratings: 10 points of {what} ±{n:.4f} (target ±{MOVE_TARGET})"
            (gross if n > GROSS * MOVE_TARGET else misses).append(line)
    return errors[:40], misses, gross


def engine_named(comment, name, row):
    """Whether a table's first line names the level's engine (None: an older line naming one engine)."""
    if f"{name} engine " in comment:
        return f"{name} engine {row['engine']}" in comment
    if f"engine {row['engine']}" in comment:
        return True
    return None


def cmd_check(args):
    data = args[0]
    strict = len(args) > 1 and args[1] == "strict"
    errors, misses, gross = check(data)
    out = ["### The tables' check\n"]
    if errors:
        out.append("Broken, so nothing lands:\n")
        out += [f"- {e}" for e in errors]
    if gross:
        out.append(f"\nMore than {GROSS} times less sure than agreed" + (", so nothing lands:" if strict else ":") + "\n")
        out += [f"- {g}" for g in gross[:12]] + ([f"- and {len(gross) - 12} more"] if len(gross) > 12 else [])
    if misses:
        out.append("\nA little less sure than agreed (they land; the games a table needs should grow):\n")
        out += [f"- {m}" for m in misses[:12]] + ([f"- and {len(misses) - 12} more"] if len(misses) > 12 else [])
    if not (errors or gross or misses):
        out.append("Whole, and every job and rating as sure as agreed.")
    summary("\n".join(out))
    if errors or (strict and gross):
        sys.exit(1)


# ------------------------------------------------------------------ what moved

def z_of(a, an, b, bn):
    d = b - a
    n = math.hypot(an, bn)
    return d, (d / n if n > 0 else 0.0)


def luck(z, count):
    """How many of `count` readings luck alone would put past `z` of their noise."""
    return count * math.erfc(z / math.sqrt(2))


MOVE_OF = {"point": (10, "10 points"), "inch": (1, "an inch"), "pound": (10, "10 pounds"),
           "step of 20": (4, "4 steps"), "whole range": (0.2, "a fifth of its range"),
           "on against off": (1, "on against off")}


def pts(x):
    return f"{x:+.2f}" if abs(x) >= 0.005 else "0.00"


def git_lines(old, new):
    """The commits between two engines that touch the games or the measure, newest first."""
    if not old or not new or old == new:
        return []
    found = {}
    for paths in GAME_PATHS:
        try:
            out = subprocess.run(["git", "log", "--format=%ct %h %s", f"{old}..{new}", "--", *paths],
                                 capture_output=True, text=True, timeout=60)
        except (OSError, subprocess.SubprocessError):
            return []
        if out.returncode != 0:
            return []
        for line in out.stdout.splitlines():
            t, rest = line.split(" ", 1)
            found[rest] = int(t)
    return sorted(found, key=lambda r: -found[r])


def cmd_changes(args):
    if len(args) < 3:
        die("usage: changes <old data> <new data> <log>")
    old, new, log = args[:3]
    om, nm = read_measured(old), read_measured(new)
    levels = [NAME[lv] for lv in LEVELS if NAME[lv] in nm and (
        NAME[lv] not in om or any(om[NAME[lv]].get(k) != nm[NAME[lv]].get(k) for k in ("engine", "run", "measured")))]
    if not levels:
        print("no level measured again", file=sys.stderr)
        return
    date = nm[levels[0]]["measured"]
    named = [WORDS[n] for n in levels]
    title = named[0] if len(named) == 1 else ", ".join(named[:-1]) + " and " + named[-1]
    out = [f"## {date}: {title[0].upper() + title[1:]} measured again", ""]
    run = nm[levels[0]].get("run")
    engines = sorted({nm[n]["engine"] for n in levels})
    befores = sorted({om[n]["engine"] for n in levels if n in om})
    out.append(f"On engine `{', '.join(short(e) for e in engines)}`"
               + (f" (the last tables: `{', '.join(short(e) for e in befores)}`)" if befores else "")
               + (f", GitHub run {run}" if run else "") + ".")
    for n in levels:
        g = int(nm[n].get("games") or 0)
        full = GAMES[KEY[n]]
        if 0 < g < full:
            out.append("")
            out.append(f"{WORDS[n][0].upper() + WORDS[n][1:]} was measured at {g:,} games, {100 * g / full:.1f}% of the "
                       f"full tables' {full:,}, so its numbers are less sure than the agreed tables' and none of it lands.")
    commits = []
    for b in befores:
        for e in engines:
            for line in git_lines(b, e):
                if line not in commits:
                    commits.append(line)
    if commits:
        out.append("")
        out.append("What changed the games or the measure since the last tables:")
        out.append("")
        out += [f"- `{c.split(' ', 1)[0]}` {c.split(' ', 1)[1] if ' ' in c else ''}" for c in commits[:20]]
        if len(commits) > 20:
            out.append(f"- and {len(commits) - 20} more")
    # Jobs.
    omen = {(r["level"], r["role"]): r for r in dict_rows(os.path.join(old, "men.csv"))} \
        if os.path.exists(os.path.join(old, "men.csv")) else {}
    nmen = [r for r in dict_rows(os.path.join(new, "men.csv")) if r["level"] in levels]
    roles = []
    for r in nmen:
        if r["role"] not in roles:
            roles.append(r["role"])
    moved_jobs = 0
    out += ["", "What a typical starter is worth above the next man up, in points a game "
                f"(\\* moved past {JOB_BAR:g} of its noise):", ""]
    out.append("| Job | " + " | ".join(f"{n} before | {n} now" for n in levels) + " |")
    out.append("| --- |" + " --- | --- |" * len(levels))
    for role in roles:
        cells = []
        for n in levels:
            r = next((x for x in nmen if x["level"] == n and x["role"] == role), None)
            o = omen.get((n, role))
            if not r:
                cells += ["", ""]
                continue
            b, bn = num(r["worth_above_backup"]) or 0.0, num(r["backup_noise"]) or 0.0
            if not o:
                cells += ["", f"{b:+.2f}"]
                continue
            a, an = num(o["worth_above_backup"]) or 0.0, num(o["backup_noise"]) or 0.0
            _, z = z_of(a, an, b, bn)
            star = "\\*" if abs(z) >= JOB_BAR else ""
            moved_jobs += 1 if star else 0
            cells += [f"{a:+.2f}", f"{b:+.2f}{star}"]
        out.append(f"| {role} | " + " | ".join(cells) + " |")
    out.append("")
    out.append(f"{moved_jobs} of {len(roles) * len(levels)} jobs moved past {JOB_BAR:g} of their noise "
               f"(luck alone would give about {luck(JOB_BAR, len(roles) * len(levels)):.1f}).")
    # Inputs.
    oin = {(r["level"], r["role"], r["input"]): r for r in dict_rows(os.path.join(old, "inputs.csv"))} \
        if os.path.exists(os.path.join(old, "inputs.csv")) else {}
    nin = [r for r in dict_rows(os.path.join(new, "inputs.csv")) if r["level"] in levels]
    moved, read_n, new_rows = [], 0, 0
    watch = [w.strip() for w in os.environ.get("AFM_WATCH", "").split(";") if w.strip()]
    watched = []
    for r in nin:
        o = oin.get((r["level"], r["role"], r["input"]))
        size, words = MOVE_OF.get(r.get("unit", ""), (1, "a step"))
        b, bn = num(r["slope"]) or 0.0, num(r["noise"]) or 0.0
        label = f"{r['level']} {r['role']} {r['input']}"
        if o is None:
            new_rows += 1
            continue
        read_n += 1
        a, an = num(o["slope"]) or 0.0, num(o["noise"]) or 0.0
        d, z = z_of(a, an, b, bn)
        line = (f"{WORDS[r['level']]}, {r['role']} {r['input']}: {words} {'were' if words.endswith('s') else 'was'} "
                f"worth {pts(a * size)} a game, now {pts(b * size)}")
        if abs(z) >= INPUT_BAR:
            moved.append((abs(d * size), line + f" ({abs(z):.1f} noises)"))
        if any(label.lower() == w.lower() for w in watch):
            watched.append(line + f" ({abs(z):.1f} noises)")
    moved.sort(key=lambda x: -x[0])
    lucky = f"luck alone would give about {luck(INPUT_BAR, read_n):.1f}"
    if moved:
        out += ["", f"Inputs whose worth moved past {INPUT_BAR:g} of their noise: {len(moved):,} of {read_n:,} "
                    f"({lucky}), the biggest first:", ""]
        out += [f"- {m[1]}" for m in moved[:30]]
    else:
        out += ["", f"No input's worth moved past {INPUT_BAR:g} of its noise ({read_n:,} read; {lucky})."]
    if len(moved) > 30:
        out.append(f"- and {len(moved) - 30} more")
    if new_rows:
        out.append(f"\n{new_rows} inputs are new in these tables.")
    if watched:
        out += ["", "The rows asked about:", ""] + [f"- {w}" for w in watched]
    # Pairs.
    osec = {(r["level"], r["what"]): r for r in dict_rows(os.path.join(old, "second.csv"))} \
        if os.path.exists(os.path.join(old, "second.csv")) else {}
    nsec = {(r["level"], r["what"]): r for r in dict_rows(os.path.join(new, "second.csv")) if r["level"] in levels}
    held_o = {k for k, r in osec.items() if k[0] in levels and r.get("holds") == "yes"}
    held_n = {k for k, r in nsec.items() if r.get("holds") == "yes"}
    out += ["", f"Pairs and rooms that hold on new games: {len(held_n)} (before {len(held_o)})."]
    for k in sorted(held_n - held_o):
        out.append(f"- now holds: {WORDS[k[0]]}, {k[1]}")
    for k in sorted(held_o - held_n):
        out.append(f"- no longer holds: {WORDS[k[0]]}, {k[1]}")
    # Flaws and tools.
    ocr = {(r["level"], r["role"], r["craft"]): r for r in dict_rows(os.path.join(old, "crafts.csv"))} \
        if os.path.exists(os.path.join(old, "crafts.csv")) else {}
    cm = []
    ncraft = 0
    for r in dict_rows(os.path.join(new, "crafts.csv")):
        if r["level"] not in levels:
            continue
        o = ocr.get((r["level"], r["role"], r["craft"]))
        a, an, b, bn = (num(o["price"]) if o else None), (num(o["price_noise"]) if o else None), \
            num(r["price"]), num(r["price_noise"])
        if None in (a, an, b, bn):
            continue
        ncraft += 1
        d, z = z_of(a, an, b, bn)
        if abs(z) >= INPUT_BAR:
            cm.append((abs(d), f"{WORDS[r['level']]}, {r['role']} {r['craft']}: {pts(a)} a game, now {pts(b)}"))
    cm.sort(key=lambda x: -x[0])
    out += ["", f"Flaws and tools whose price moved past {INPUT_BAR:g} of its noise: {len(cm)} of {ncraft:,}."]
    out += [f"- {c[1]}" for c in cm[:15]]
    # How sure.
    errors, misses, gross = check(new)
    out += [""]
    if misses or gross:
        allm = gross + misses
        more = f"; and {len(allm) - 5} more" if len(allm) > 5 else ""
        out.append("Less sure than agreed: " + "; ".join(allm[:5]) + more + ".")
    else:
        out.append("Every job and rating is as sure as agreed.")
    entry = "\n".join(out) + "\n"
    body = ""
    if os.path.exists(log):
        with open(log) as f:
            text = f.read()
        body = text.split("\n## ", 1)[1] if "\n## " in text else ""
        body = ("## " + body) if body else ""
    with open(log, "w") as f:
        f.write(LOG_HEAD + "\n" + entry + ("\n" + body if body else ""))
    summary(entry)


COMMANDS = {"candidates": cmd_candidates, "changed": cmd_changed, "plan": cmd_plan, "merge": cmd_merge,
            "check": cmd_check, "changes": cmd_changes}

if __name__ == "__main__":
    if len(sys.argv) < 2 or sys.argv[1] not in COMMANDS:
        print(__doc__, file=sys.stderr)
        sys.exit(2)
    COMMANDS[sys.argv[1]](sys.argv[2:])
