#!/usr/bin/env python3
"""Record how far the move from C++ to Rust has come.

Usage: tools/progress.py

Adds a line to docs/progress.txt with the time, the number of lines in Rust,
the number of lines in C and C++, and the commit they were counted in.

All lines count, including comments and blank lines.  The files are read from
the current commit, so uncommitted changes are not included.
"""
import subprocess
import sys
from datetime import datetime
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
OUTPUT = ROOT / "docs" / "progress.txt"
HEADER = "# timestamp rust_lines c_cpp_lines commit\n"

RUST = ["*.rs"]
C_CPP = [
    "cpp/*.c", "cpp/*.cc", "cpp/*.cpp", "cpp/*.h",
    # bundled libraries and examples, which are not part of the engine
    ":!cpp/lib_win32", ":!cpp/lib_macosx", ":!cpp/contrib",
]


def git(*args):
    return subprocess.run(["git", "-C", str(ROOT), *args], stdout=subprocess.PIPE)


def count_lines(commit, paths):
    # prints "<commit>:<path>\0<count>" for each file
    result = git("grep", "--text", "--count", "-z", "-e", "", commit, "--", *paths)
    if result.returncode > 1:  # 1 means that there are no such files
        sys.exit("git grep failed")
    return sum(int(line.rsplit(b"\0", 1)[1]) for line in result.stdout.splitlines())


def main():
    result = git("rev-parse", "HEAD")
    if result.returncode != 0:
        sys.exit("cannot find the current commit")
    commit = result.stdout.decode().strip()

    timestamp = datetime.now().astimezone().isoformat(timespec="seconds")
    line = f"{timestamp} {count_lines(commit, RUST)} {count_lines(commit, C_CPP)} {commit}\n"

    is_new = not OUTPUT.exists()
    with OUTPUT.open("a", encoding="ascii") as f:
        f.write(HEADER * is_new + line)
    print(line, end="")


if __name__ == "__main__":
    main()
