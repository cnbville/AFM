#!/usr/bin/env python3
"""Exercise AFM's desktop protocol in a disposable home. Use a generated seed 7 world for replay."""
import argparse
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


def test_game(game, home, source, check_stamp):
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
    call("open_world", {"path": str(demo)})
    assert not call("start_career", coach)["open_development"]
    call("practice_plan", {"id": pid, "recovery": 1}, reject=True)
    standard = save("Standard career", 2)
    assert not call("load", {"path": str(standard)})["open_development"]
    assert not call("player_dev", {"id": pid})["plan"]["open_development"]
    print("PASS both career modes, weekly replay, restricted commands, v2 and v3 reload, mismatched versions")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("binary", type=Path, help="Path to afm_play")
    parser.add_argument("--world", type=Path, help="Generated seed7-04-v2.afmsave from the career test")
    parser.add_argument("--check-stamp", action="store_true", help="Require a Git build timestamp on new saves")
    args = parser.parse_args()
    if not __debug__:
        parser.error("Run with Python assertions enabled")
    if args.check_stamp and not args.world:
        parser.error("--check-stamp requires --world")
    env = dict(os.environ, AFM_AI_FAKE="1", RAYON_NUM_THREADS="2")
    env.pop("AFM_AI_KEY", None)
    with tempfile.TemporaryDirectory(prefix="afm-gen2-run-") as home:
        with subprocess.Popen([str(args.binary.resolve()), "--game", home], stdin=subprocess.PIPE,
                              stdout=subprocess.PIPE, env=env) as game:
            try:
                test_game(game, Path(home), args.world, args.check_stamp)
            finally:
                game.stdin.close()
                try:
                    game.wait(timeout=15)
                except subprocess.TimeoutExpired:
                    game.terminate()
                    raise
            assert game.returncode == 0


if __name__ == "__main__":
    main()
