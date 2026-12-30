#!/usr/bin/env python3
"""Build EDGE.WAD: add the standard DDF, RTS and COAL files to a base wad.

Usage: mkewad.py <base.wad> <definitions dir> <output.wad>

Lumps in the base wad with the same names are replaced, so the output of
a previous run is also usable as the base.
"""
import os
import struct
import sys

LUMPS = [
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
    ("COALAPI",  "coal_api.ec"),
    ("COALHUDS", "coal_hud.ec"),
]


def main():
    if len(sys.argv) != 4:
        sys.exit(__doc__)
    base, defs, output = sys.argv[1:]

    with open(base, "rb") as f:
        wad = f.read()
    magic, count, start = struct.unpack_from("<4sii", wad)
    if magic not in (b"PWAD", b"IWAD"):
        sys.exit("%s is not a wad file" % base)

    replaced = {name.encode() for name, _ in LUMPS}
    lumps = []
    for i in range(count):
        pos, size, name = struct.unpack_from("<ii8s", wad, start + i * 16)
        name = name.split(b"\0")[0]
        if name not in replaced:
            lumps.append((name, wad[pos:pos + size]))

    for name, filename in LUMPS:
        with open(os.path.join(defs, filename), "rb") as f:
            lumps.append((name.encode(), f.read()))

    body, directory = b"", b""
    for name, data in lumps:
        directory += struct.pack("<ii8s", 12 + len(body), len(data), name)
        body += data

    with open(output, "wb") as f:
        f.write(struct.pack("<4sii", b"PWAD", len(lumps), 12 + len(body)))
        f.write(body + directory)
    print("%s: %d lumps" % (output, len(lumps)))


if __name__ == "__main__":
    main()
