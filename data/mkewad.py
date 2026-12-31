#!/usr/bin/env python3
"""Build EDGE.WAD and EDGEDS.WAD.

Usage: mkewad.py <base.wad> <definitions dir> <edge.wad> <edgeds.wad>

EDGE.WAD is the base wad plus the COAL functions of the engine.  EDGEDS.WAD
has the standard DDF and RTS files and the status bar for Doom.  Lumps in the base wad with the names of any of
these files are left out, so an old EDGE.WAD which still contains the
definitions is also usable as the base.
"""
import os
import struct
import sys

DEFINITIONS = [
    ("DDFLANG",  "language.ldf"),
    ("DDFSFX",   "sounds.ddf"),
    ("DDFCOLM",  "colmap.ddf"),
    ("DDFIMAGE", "images.ddf"),
    ("DDFFONT",  "fonts.ddf"),
    ("DDFSTYLE", "styles.ddf"),
    ("DDFATK",   "attacks.ddf"),
    ("DDFWEAP",  "weapons.ddf"),
    ("DDFTHING", "things.ddf"),
    ("DDFPLAY",  "playlist.ddf"),
    ("DDFLINE",  "lines.ddf"),
    ("DDFSECT",  "sectors.ddf"),
    ("DDFSWTH",  "switch.ddf"),
    ("DDFANIM",  "anims.ddf"),
    ("DDFGAME",  "games.ddf"),
    ("DDFLEVL",  "levels.ddf"),
    ("RSCRIPT",  "rscript.rts"),
    ("TNTLANG",  "lang_tnt.ldf"),
    ("PLUTLANG", "lang_plut.ldf"),
    ("COALHUDS", "coal_hud.ec"),
]

ENGINE = [
    ("COALAPI",  "coal_api.ec"),
]


def read_wad(filename):
    with open(filename, "rb") as f:
        wad = f.read()
    magic, count, start = struct.unpack_from("<4sii", wad)
    if magic not in (b"PWAD", b"IWAD"):
        sys.exit("%s is not a wad file" % filename)

    lumps = []
    for i in range(count):
        pos, size, name = struct.unpack_from("<ii8s", wad, start + i * 16)
        lumps.append((name.split(b"\0")[0], wad[pos:pos + size]))
    return lumps


def read_files(directory, files):
    lumps = []
    for name, filename in files:
        with open(os.path.join(directory, filename), "rb") as f:
            lumps.append((name.encode(), f.read()))
    return lumps


def write_wad(filename, lumps):
    body, directory = b"", b""
    for name, data in lumps:
        directory += struct.pack("<ii8s", 12 + len(body), len(data), name)
        body += data

    with open(filename, "wb") as f:
        f.write(struct.pack("<4sii", b"PWAD", len(lumps), 12 + len(body)))
        f.write(body + directory)
    print("%s: %d lumps" % (filename, len(lumps)))


def main():
    if len(sys.argv) != 5:
        sys.exit(__doc__)
    base, directory, edge_wad, definitions_wad = sys.argv[1:]

    replaced = {name.encode() for name, _ in DEFINITIONS + ENGINE}
    lumps = [lump for lump in read_wad(base) if lump[0] not in replaced]

    write_wad(edge_wad, lumps + read_files(directory, ENGINE))
    write_wad(definitions_wad, read_files(directory, DEFINITIONS))


if __name__ == "__main__":
    main()
