#!/usr/bin/env python3
"""Exercise AFM's desktop protocol in a disposable home. Use a generated seed 7 world for replay."""
import argparse
from contextlib import contextmanager
import json
import os
from pathlib import Path
import re
import shutil
import struct
import subprocess
import tempfile


def header(path):
    with path.open("rb") as stream:
        assert stream.read(8) == b"AFMWORLD"
        version, length = struct.unpack("<II", stream.read(8))
        return version, json.loads(stream.read(length))


def focus_codes():
    attributes = Path(__file__).resolve().parents[1] / "crates/afm-engine/src/attributes.rs"
    keys = attributes.read_text().split("pub const ATTRIBUTE_KEYS:", 1)[1].split("];", 1)[0]
    names = re.findall(r'"(\w+)"', keys)
    assert len(names) == 68
    return [names.index("finesseRush"), names.index("playRecognition")]


def test_focus_menus(call, rows):
    """Use only the menu data sent to the coach. Never synthesize a missing option."""
    drills = {
        "QB": "quickRelease", "RB": "ballSecurity", "WR": "routeRunning",
        "TE": "catching", "OT": "passBlocking", "IOL": "handUse", "EDGE": "finesseRush",
        "DT": "blockShedding", "LB": "tackling", "CB": "manCoverage", "S": "zoneCoverage",
        "K": "longKickAccuracy", "P": "puntPlacement", "LS": "longSnapping",
    }
    plans = {}
    for pos, drill in drills.items():
        row = next((p for p in rows if p["pos"] == pos), None)
        if not row:
            continue
        pid = row["id"]
        player = call("player_dev", {"id": pid})
        assert player["may_plan"] and player["plan"]["open_development"]
        choices = player["craft"]["ratings"]
        assert choices == player["plan"]["options"]
        codes = {o["key"]: o["code"] for o in choices}
        assert len(codes) == len(choices)
        assert drill in codes and "playRecognition" in codes, (pos, codes)
        second = "release" if pos == "WR" else "playRecognition"
        keys = [codes[drill], codes[second]]
        for points in (keys[:1], keys):
            picked = call("practice_points", {"id": pid, "points": points})
            assert picked["craft"]["by"] == "you"
            assert [pt["code"] for pt in picked["craft"]["points"]] == points, (pos, points)
            companion = picked["plan"]["second_focus"]
            if len(points) == 1:
                assert companion is None
            else:
                assert companion["key"] == second and companion["label"]
        call("practice_points", {"id": pid, "points": keys[:1] * 2}, reject=True)
        plans[pid] = keys
        print("Assigned", pos, pid, drill, second, flush=True)
    missing = sorted(set(drills) - {p["pos"] for p in rows})
    assert len(plans) == len(drills) - len(missing)
    print("Roster positions exercised", len(plans), "of 14, absent from this roster", missing, flush=True)
    return plans


def command_channel(game):
    def call(cmd, args=None, reject=False):
        request = json.dumps(dict(cmd=cmd, args=args or {})).encode()
        game.stdin.write(struct.pack("<BI", 1, len(request)) + request)
        game.stdin.flush()
        frame = game.stdout.read(5)
        if len(frame) != 5:
            raise RuntimeError(f"AFM exited during {cmd}")
        kind, length = struct.unpack("<BI", frame)
        raw = game.stdout.read(length)
        assert len(raw) == length and kind == (3 if reject else 2), (cmd, raw[:220])
        return raw.decode() if reject else json.loads(raw)

    return call


def test_game(call, home, source, check_stamp, check_positions=False):
    def wrong_version(path, version, expected):
        copy = home / "mismatched.afmsave"
        shutil.copyfile(path, copy)
        with copy.open("r+b") as f:
            f.seek(8)
            f.write(struct.pack("<I", version))
        message = call("load", {"path": str(copy)}, reject=True)
        assert expected in message, message[:250]
        assert not call("hello")["loaded"]
        copy.unlink()

    keys = focus_codes()
    assert not call("hello")["loaded"]
    library = call("library")
    assert Path(library["home"]).resolve() == home.resolve()
    assert not library["saves"] and not library["worlds"]
    invalid = home / "future.afmsave"
    invalid.write_bytes(b"AFMWORLD" + struct.pack("<I", 4))
    message = call("load", {"path": str(invalid)}, reject=True)
    assert "world file format 4" in message and not call("hello")["loaded"], message[:250]
    print("PASS isolated home, desktop commands, rejected future version, focus codes", keys, flush=True)
    if source is None:
        return

    version, meta = header(source)
    assert version == 2 and meta["seed"] == 7 and not meta.get("career")
    demo = home / "worlds/Gen 2 demo.afmworld"
    demo.parent.mkdir(exist_ok=True)
    shutil.copyfile(source, demo)
    worlds = call("library")["worlds"]
    assert len(worlds) == 1 and worlds[0]["meta"]["seed"] == 7
    wrong_version(demo, 3, "development rule disagree")
    call("open_world", {"path": worlds[0]["path"]})
    job = call("jobs", {"level": "college"})["jobs"][0]["ref"]
    coach = dict(name="Test Coach", age=41, background="college_assistant", job=job, start="head", seed=99)
    call("start_career_seat", dict(coach, open_development="invalid"), reject=True)
    assert call("start_career_seat", dict(coach, open_development=True))["open_development"]
    rows = call("roster")["rows"]
    player = next(p for p in rows if p["pos"] == "EDGE")
    pid = player["id"]
    dev = call("practice_points", {"id": pid, "points": keys})
    assert dev["may_plan"] and dev["plan"]["open_development"] and dev["plan"]["weekly_strength"]
    call("practice_plan", {"id": pid, "recovery": 9}, reject=True)
    assert call("practice_plan", {"id": pid, "recovery": 2})["plan"]["recovery"] == 2

    def save(name, version):
        path = Path(call("save", {"name": name})["saved"])
        assert path.parent.resolve() == (home / "saves").resolve()
        actual, meta = header(path)
        assert actual == version
        if check_stamp:
            assert re.fullmatch(r"\d{4}-\d\d-\d\d \d\d:\d\d UTC", meta.get("code") or "")
        print(name, "version", actual, "bytes", path.stat().st_size, flush=True)
        return path

    def practice():
        for _ in range(9):
            call("day")
            receipt = call("player_dev", {"id": pid})["plan"]["instruction"]
            if receipt:
                work = receipt["work"]
                assert [x["label"] for x in work[:2]] == ["Finesse rush", "Play recognition"], work
                assert all(set(x) == {"label", "minutes"} for x in work)
                assert sum(x["minutes"] for x in work[:2]) <= 30
                print("EDGE", pid, receipt, flush=True)
                return receipt
        raise AssertionError("Practice never recorded a week")

    before = save("Before practice", 3)
    paid = practice()
    after = save("After practice", 3)
    assert before != after
    wrong_version(after, 2, "development rule disagree")
    assert call("load", {"path": str(before)})["open_development"]
    assert practice() == paid
    call("load", {"path": str(after)})
    restored = call("player_dev", {"id": pid})["plan"]
    assert restored["recovery"] == 2 and restored["instruction"] == paid
    if check_positions:
        plans = test_focus_menus(call, rows)
        assignments = save("Position priorities", 3)
        assert call("load", {"path": str(assignments)})["open_development"]
        for player_id, codes in plans.items():
            current = call("player_dev", {"id": player_id})
            assert [pt["code"] for pt in current["craft"]["points"]] == codes
        print("PASS retained both focus choices after reload for", len(plans), "players", flush=True)
        promoted = call("practice_plan", {"id": pid, "focus": ""})
        assert promoted["plan"]["second_focus"] is None
        assert promoted["plan"]["focus"] == "playRecognition"
        assert promoted["craft"]["set"] == 1 and promoted["plan"]["recovery"] == 2
        print("PASS removing the first EDGE priority retains the second and the injury plan", flush=True)
    call("open_world", {"path": str(demo)})
    assert not call("start_career", coach)["open_development"]
    call("practice_plan", {"id": pid, "recovery": 1}, reject=True)
    standard = save("Standard career", 2)
    assert not call("load", {"path": str(standard)})["open_development"]
    assert not call("player_dev", {"id": pid})["plan"]["open_development"]
    print("PASS both career modes, weekly replay, restricted commands, v2 and v3 reload, mismatched versions")


@contextmanager
def desktop(binary, home):
    env = dict(os.environ, AFM_AI_FAKE="1", RAYON_NUM_THREADS="2", RUST_MIN_STACK="16777216")
    env.pop("AFM_AI_KEY", None)
    with subprocess.Popen([str(binary.resolve()), "--game", str(home)], stdin=subprocess.PIPE,
                          stdout=subprocess.PIPE, env=env) as game:
        try:
            yield command_channel(game)
        finally:
            game.stdin.close()
            try:
                game.wait(timeout=30)
            except subprocess.TimeoutExpired:
                game.terminate()
                raise
        assert game.returncode == 0


def compatibility(candidate, prior, home, source):
    """Use a real prior AFM binary to write a career and then read it back."""
    version, meta = header(source)
    assert version == 2 and not meta.get("career")
    demo = home / "worlds" / "Compatibility.afmworld"
    demo.parent.mkdir(parents=True, exist_ok=True)
    shutil.copyfile(source, demo)

    def save(call, name, version):
        saved = Path(call("save", {"name": name})["saved"])
        assert saved.parent.resolve() == (home / "saves").resolve()
        assert header(saved)[0] == version
        return saved

    def snapshot(call, pid):
        d = call("player_dev", {"id": pid})
        assert d["may_plan"] and not d["plan"].get("open_development", False)
        assert not d["plan"].get("instruction") and d["plan"].get("recovery", 0) == 0
        return (d["plan"]["rest"], d["plan"]["focus"], [p["code"] for p in d["craft"]["points"]])

    with desktop(prior, home) as call:
        call("open_world", {"path": str(demo)})
        job = call("jobs", {"level": "college"})["jobs"][0]["ref"]
        coach = dict(name="Test Coach", age=41, background="college_assistant", job=job, start="head", seed=99)
        status = call("start_career_seat", coach)
        assert "open_development" not in status, "Expected a pre-Gen 2 reader"
        pid = next(p["id"] for p in call("roster")["rows"] if p["pos"] == "EDGE")
        call("practice_points", {"id": pid, "points": focus_codes()})
        call("practice_plan", {"id": pid, "rest": 1})
        expected = snapshot(call, pid)
        assert expected == (1, "finesseRush", focus_codes())
        original = save(call, "Original career", 2)
        print("Prior game saved a v2 career for EDGE", pid, expected, flush=True)

    with desktop(candidate, home) as call:
        assert not call("load", {"path": str(original)})["open_development"]
        assert snapshot(call, pid) == expected
        call("practice_plan", {"id": pid, "recovery": 2}, reject=True)
        assert snapshot(call, pid) == expected
        standard = save(call, "Retained career", 2)
        assert standard != original
        call("open_world", {"path": str(demo)})
        assert call("start_career_seat", dict(coach, open_development=True))["open_development"]
        alternate = save(call, "Separate new career", 3)
        print("Candidate kept the old career in v2 and wrote a fresh open career in v3", flush=True)

    with desktop(prior, home) as call:
        message = call("load", {"path": str(alternate)}, reject=True)
        assert "world file format 3" in message and "up to 2" in message, message[:250]
        assert not call("hello")["loaded"]
        call("load", {"path": str(standard)})
        assert snapshot(call, pid) == expected
        print("PASS original game reads the candidate's standard v2 save with both choices and rest intact")
        print("PASS original game refuses the separate v3 career")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("binary", type=Path, help="Path to afm_play")
    parser.add_argument("--world", type=Path, help="Generated seed7-04-v2.afmsave from the career test")
    parser.add_argument("--check-stamp", action="store_true", help="Require a Git build timestamp on new saves")
    parser.add_argument("--check-positions", action="store_true", help="Assign and reload two priorities at each represented position")
    parser.add_argument("--legacy-binary", type=Path, help="Round-trip a generated career through a pre-Gen 2 afm_play")
    args = parser.parse_args()
    if not __debug__:
        parser.error("Run with Python assertions enabled")
    if (args.check_stamp or args.check_positions or args.legacy_binary) and not args.world:
        parser.error("Save, position and compatibility checks require --world")
    if args.legacy_binary:
        with tempfile.TemporaryDirectory(prefix="afm-gen2-legacy-") as home:
            compatibility(args.binary, args.legacy_binary, Path(home), args.world)
        if not (args.check_stamp or args.check_positions):
            return
    with tempfile.TemporaryDirectory(prefix="afm-gen2-run-") as home:
        with desktop(args.binary, home) as call:
            test_game(call, Path(home), args.world, args.check_stamp, args.check_positions)


if __name__ == "__main__":
    main()
