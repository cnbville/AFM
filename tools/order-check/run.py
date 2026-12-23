#!/usr/bin/env python3
"""Runs the order check: decimals added up in a random order, and ties a random
order settles (README.md).

  python3 tools/order-check/run.py            every crate of the workspace
  python3 tools/order-check/run.py cases      only the check's own cases
  python3 tools/order-check/run.py -p afm-tools   cargo's own arguments

It builds the check with the one compiler version it is written for, proves
it on cases.rs, then lets cargo run it over our crates (a `cargo check`, no
machine code). Any finding fails it.
"""
import hashlib
import json
import os
import pathlib
import re
import subprocess
import sys

# The compiler's insides change with every version, so the check is tied to
# one. To move it on: change this, run `run.py cases`, fix what no longer
# compiles.
TOOLCHAIN = "1.100.1"
HERE = pathlib.Path(__file__).resolve().parent
ROOT = HERE.parent.parent


def out(*cmd):
    return subprocess.run(cmd, check=True, capture_output=True, text=True).stdout.strip()


def install():
    have = subprocess.run(["rustup", "component", "list", "--installed", "--toolchain", TOOLCHAIN],
                          capture_output=True, text=True).stdout
    if "rustc-dev" not in have or "llvm-tools" not in have:
        subprocess.run(["rustup", "toolchain", "install", TOOLCHAIN, "--profile", "minimal",
                        "-c", "rustc-dev", "-c", "llvm-tools", "--no-self-update"], check=True)


def build(target):
    """The check, named by its own text so cargo checks again when it changes."""
    src = HERE / "order_check.rs"
    text = b"".join(f.read_bytes() for f in (src, HERE / "ties.rs"))
    name = hashlib.sha256(text + TOOLCHAIN.encode()).hexdigest()[:12]
    home = target / "order-check" / name
    driver = home / "order-check"
    sysroot = out("rustc", f"+{TOOLCHAIN}", "--print", "sysroot")
    if not driver.exists():
        home.mkdir(parents=True, exist_ok=True)
        part = home / "part"
        subprocess.run(["rustc", f"+{TOOLCHAIN}", "--edition", "2024", "-O", "-D", "warnings", str(src),
                        "-o", str(part), "-C", f"link-arg=-Wl,-rpath,{sysroot}/lib"],
                       check=True, env={**os.environ, "RUSTC_BOOTSTRAP": "1"})
        part.rename(driver)
    return home, driver, sysroot


def cases(home, driver, sysroot):
    """Every line marked BAD in cases.rs is found, and no other."""
    src = HERE / "cases.rs"
    r = subprocess.run([str(driver), "rustc", "--edition", "2024", "--crate-type", "lib", "--emit=metadata",
                        "--out-dir", str(home), "--error-format=short", "--sysroot", sysroot, str(src)],
                       capture_output=True, text=True, env={**os.environ, "ORDER_CHECK_FACTS": str(home / "cases")})
    if r.returncode:
        sys.exit(f"the cases don't compile:\n{r.stderr}")
    got = {int(n) for n in re.findall(r"cases\.rs:(\d+):\d+: warning: random-order", r.stderr)}
    want = {i for i, l in enumerate(src.read_text().splitlines(), 1) if "// BAD" in l}
    for n in sorted(want - got):
        print(f"cases.rs:{n}: not found")
    for n in sorted(got - want):
        print(f"cases.rs:{n}: found, but it is right")
    if got != want:
        sys.exit(1)
    print(f"The check's own cases: {len(want)} found, nothing else flagged.")


def main():
    args = sys.argv[1:]
    install()
    target = pathlib.Path(os.environ.get("CARGO_TARGET_DIR", ROOT / "target")).resolve()
    home, driver, sysroot = build(target)
    cases(home, driver, sysroot)
    if args == ["cases"]:
        return
    env = {**os.environ, "RUSTC_WORKSPACE_WRAPPER": str(driver), "ORDER_CHECK_FACTS": str(home / "facts")}
    p = subprocess.Popen(["cargo", f"+{TOOLCHAIN}", "check", "--message-format=json", *(args or ["--workspace"])],
                         cwd=ROOT, env=env, stdout=subprocess.PIPE, text=True)
    found = set()
    for line in p.stdout:
        m = json.loads(line)
        if m.get("reason") != "compiler-message":
            continue
        m = m["message"]
        if m["message"].startswith("random-order "):
            at = next(s for s in m["spans"] if s["is_primary"])
            found.add((at["file_name"], at["line_start"], m["message"], at["text"][0]["text"].strip()))
        elif m["level"] == "error":
            print(m["rendered"])
    if p.wait():
        sys.exit("cargo check failed")
    for file, line, what, text in sorted(found):
        print(f"{file}:{line}: {what}\n    {text}")
    if found:
        print(f"\n{len(found)} found. The same seed can build another world when these come out another way:"
              "\nsort by a key first, settle ties with one, or walk a BTreeMap (tools/order-check/README.md).")
        sys.exit(1)
    print("No decimals added up and no ties settled in a random order.")


if __name__ == "__main__":
    main()
