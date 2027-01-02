#!/usr/bin/env python3
"""Compares the gameplay of two versions of EDGE.  See README.md.

    compare.py levels --old OLD/target/release/edge --new target/release/edge
"""

import argparse
import concurrent.futures
import filecmp
import os
import pathlib
import shutil
import subprocess
import sys
import tempfile

import formats

# A breakpoint stops the game to save after 700 tics, and to load this after 1400.
SAVEGAME_COMMANDS = """
set pagination off
set confirm off
handle all nostop noprint pass
handle SIGTRAP stop noprint nopass
break P_Ticker
ignore 1 700
run
call (void)_Z18G_DeferredSaveGameiPKc(1,"x")
ignore 1 699
continue
call (void)_Z18G_DeferredLoadGamei(1)
disable
continue
"""

# Not played, see bug 39 in docs/observed-bugs.md.
EXCLUDED = {("TNT", "MAP31")}

OPTION_SETS = {
    "nightmare": "-skill 5 -fast -itemrespawn -blood",
    "infight": "-skill 2 -infight -true3d -kick -blood",
    "deathmatch": "-skill 3 -deathmatch -infight",
    "altdeath": "-skill 4 -altdeath -fast -itemrespawn -notrue3d -noextras",
}


def wad(name):
    """The path in EDGE_TEST_DOOM, EDGE_TEST_DOOM2 and so on, or None."""
    return os.environ.get(f"EDGE_TEST_{name}")


class Game:
    """One game to play with both versions."""

    def __init__(self, name, iwad, level, arguments, tics, gdb=False):
        self.name = f"{name}-{level}"
        self.iwad = iwad
        self.level = level
        self.arguments = arguments
        self.tics = tics
        self.gdb = gdb


def levels():
    doom = [f"E{e}M{m}" for e in range(1, 5) for m in range(1, 10)]
    doom2 = [f"MAP{m:02}" for m in range(1, 33)]
    wads = {"DOOM": doom, "DOOM2": doom2, "TNT": doom2, "PLUTONIA": doom2}
    arguments = ["-skill", "4", "-bots", "3"]
    return [
        Game(w, w, level, arguments, 2100)
        for w in wads
        for level in wads[w]
        if (w, level) not in EXCLUDED
    ]


def options():
    wads = {
        "DOOM": "E1M1 E1M3 E2M2 E3M6 E4M1",
        "DOOM2": "MAP02 MAP08 MAP13 MAP15 MAP22 MAP28 MAP29",
    }
    return [
        Game(name, w, level, [*text.split(), "-bots", "3"], 4200)
        for name, text in OPTION_SETS.items()
        for w in wads
        for level in wads[w].split()
    ]


def savegames():
    wads = {"DOOM": "E1M1 E1M3 E1M8 E3M6", "DOOM2": "MAP07 MAP12 MAP16", "PLUTONIA": "MAP11"}
    return [
        Game(f"bots{bots}", w, level, ["-skill", "4", "-bots", bots], 2100, gdb=True)
        for bots in "03"
        for w in wads
        for level in wads[w].split()
    ]


def level_formats(directory):
    """Levels of Doom II as Hexen levels."""
    games = []
    for level in ("MAP01", "MAP07", "MAP16"):
        file = directory / f"hexen_{level}.wad"
        formats.write_wad(file, formats.hexen_level(wad("DOOM2"), level))
        arguments = ["-file", str(file), "-skill", "4", "-bots", "3"]
        games.append(Game("hexen", "DOOM2", level, arguments, 2100))
    return games


def play(program, game, states):
    """Writes the checksum of each tic.  Returns an error, or None."""
    program = pathlib.Path(program).absolute()
    with tempfile.TemporaryDirectory(prefix="edge-home-") as home:
        command = [program, "-home", home, "-windowed", "-width", "320", "-height", "200"]
        command += ["-nosound", "-nomusic", "-iwad", wad(game.iwad), "-warp", game.level]
        command += ["-seed", "12345", *game.arguments]
        command += ["-record-state", states, "-record-tics", str(game.tics)]
        if game.gdb:
            script = pathlib.Path(home, "commands.gdb")
            script.write_text(SAVEGAME_COMMANDS)
            command = ["gdb", "-batch", "-x", script, "--args", *command]
        # edge.wad is two directories above target/release/edge
        environment = dict(os.environ, SDL_VIDEODRIVER="offscreen", SDL_AUDIODRIVER="dummy")
        try:
            with open(states.with_suffix(".log"), "wb") as log:
                result = subprocess.run(
                    command,
                    cwd=program.parents[2],
                    env=environment,
                    stdout=log,
                    stderr=subprocess.STDOUT,
                    timeout=300,
                )
        except subprocess.TimeoutExpired:
            return "timeout"
    return f"exit code {result.returncode}" if result.returncode else None


def compare(game, programs, output):
    files = [output / f"{game.name}-{version}.txt" for version in ("old", "new")]
    errors = [play(program, game, file) for program, file in zip(programs, files)]
    if not all(file.exists() and file.stat().st_size for file in files):
        return f"no result: {errors}"
    if not filecmp.cmp(*files, shallow=False):
        old, new = [file.read_text().splitlines() for file in files]
        same = next((i for i, (a, b) in enumerate(zip(old, new)) if a != b), min(len(old), len(new)))
        return f"different from tic {same + 1}"
    # both may end early for the same reason
    return f"same, but {errors}" if any(errors) else None


def main():
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    kinds = {"levels": levels, "options": options, "savegames": savegames, "formats": None}
    parser.add_argument("kind", choices=kinds)
    parser.add_argument("--old", required=True, help="the program to compare with")
    parser.add_argument("--new", required=True)
    parser.add_argument("--jobs", type=int, default=8)
    parser.add_argument("--only", default="", help="only games with this in their name")
    args = parser.parse_args()

    output = pathlib.Path(tempfile.mkdtemp(prefix="edge-compare-"))
    games = level_formats(output) if args.kind == "formats" else kinds[args.kind]()
    chosen = [game for game in games if args.only in game.name]
    games = [game for game in chosen if wad(game.iwad)]
    if len(games) < len(chosen):
        print(f"{len(chosen) - len(games)} games left out: their EDGE_TEST_ variable is missing")

    same = 0
    with concurrent.futures.ThreadPoolExecutor(args.jobs) as pool:
        results = pool.map(lambda game: compare(game, (args.old, args.new), output), games)
        for game, problem in zip(games, results):
            same += problem is None or problem.startswith("same")
            if problem:
                print(f"{game.name}: {problem}")
    print(f"{same} of {len(games)} games are the same")
    if same == len(games) > 0:
        shutil.rmtree(output)
        return 0
    print(f"The checksums and messages are in {output}")
    return 1


if __name__ == "__main__":
    sys.exit(main())
