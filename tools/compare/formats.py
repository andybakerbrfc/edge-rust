"""Changes levels of Doom into other formats."""

import struct

LUMPS_OF_A_LEVEL = 11


def read_wad(path):
    """The names and contents of all lumps."""
    with open(path, "rb") as file:
        data = file.read()
    count, directory = struct.unpack_from("<II", data, 4)
    lumps = []
    for i in range(count):
        start, size, name = struct.unpack_from("<II8s", data, directory + 16 * i)
        lumps.append((name.rstrip(b"\0").decode("latin-1"), data[start : start + size]))
    return lumps


def write_wad(path, lumps):
    body = b""
    directory = b""
    for name, data in lumps:
        directory += struct.pack("<II8s", 12 + len(body), len(data), name.encode("latin-1"))
        body += data
    header = b"PWAD" + struct.pack("<II", len(lumps), 12 + len(body))
    with open(path, "wb") as file:
        file.write(header + body + directory)


def hexen_level(iwad, level):
    """A level of Doom in the format of Hexen.

    Some things start above the floor.  The numbers of the lines stay, although
    they mean something else in Hexen."""
    lumps = read_wad(iwad)
    start = [name for name, _ in lumps].index(level)
    result = []
    for name, data in lumps[start : start + LUMPS_OF_A_LEVEL]:
        if name == "THINGS":
            data = b"".join(hexen_thing(i, t) for i, t in enumerate(struct.iter_unpack("<hhhHH", data)))
        elif name == "LINEDEFS":
            data = b"".join(hexen_line(line) for line in struct.iter_unpack("<HHHHhHH", data))
        result.append((name, data))
    return result + [("BEHAVIOR", b"ACS\0" + bytes(12))]


def hexen_thing(number, thing):
    x, y, angle, kind, options = thing
    height = [0, 8, 24][number % 3]
    tag = number % 7
    return struct.pack("<hhhhhHHB5s", tag, x, y, height, angle, kind, options & 15, 0, bytes(5))


def hexen_line(line):
    start, end, flags, special, _tag, right, left = line
    # the lock of a door with a key
    is_door = special in (1, 26, 27, 28, 31, 117)
    arguments = bytes([special & 255 if is_door else 0, 0, 0, 0, 0])
    return struct.pack("<HHHB5sHH", start, end, flags, special & 255, arguments, right, left)
