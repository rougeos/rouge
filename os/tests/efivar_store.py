"""The entries of an OVMF variable store file, deleted ones included
(task T2270, a probe)."""
import collections
import struct
import uuid

VENDORS = {"8be4df61-93ca-11d2-aa0d-00e098032b8c": "global", "d719b2cb-3d3a-4596-a3bc-dad00e67656f": "image-security",
           "4a67b082-0a4c-41cf-b6c7-440b29bb8c4f": "loader", "eb704011-1402-11d3-8e77-00a0c969723b": "mtc",
           "4466e527-f888-45c4-be44-918f1fb07fb6": "rouge", "605dab50-e046-4300-abb6-3dd810dd8b23": "shim"}
STATES = {0x3F: "live", 0x3C: "deleted", 0x3D: "deleted", 0x3E: "replacing", 0x7F: "header-only"}


def read(path):
    """(entries, used bytes, size of the store). An entry is
    (vendor, name, state, attributes, data bytes, all its bytes)."""
    data = open(path, "rb").read()
    assert data[0x28:0x2C] == b"_FVH", "not a firmware volume"
    start = struct.unpack_from("<H", data, 0x30)[0]
    size = struct.unpack_from("<I", data, start + 16)[0]
    at, out = start + 28, []
    while True:
        at = (at + 3) & ~3
        if at + 60 > start + size or struct.unpack_from("<H", data, at)[0] != 0x55AA:
            break
        state, attributes = data[at + 2], struct.unpack_from("<I", data, at + 4)[0]
        name_size, data_size = struct.unpack_from("<II", data, at + 36)
        guid = str(uuid.UUID(bytes_le=data[at + 44:at + 60]))
        name = data[at + 60:at + 60 + name_size].decode("utf-16-le", "replace").rstrip("\0")
        out.append((VENDORS.get(guid, guid), name, STATES.get(state, hex(state)), attributes, data_size,
                    60 + name_size + data_size))
        at += 60 + name_size + data_size
    return out, at - start, size


def table(path):
    entries, used, size = read(path)
    rows = collections.defaultdict(lambda: [0, 0, 0, 0])  # live, not live, bytes, data size
    for vendor, name, state, attributes, data_size, total in entries:
        row = rows[vendor, name]
        row[0 if state == "live" else 1] += 1
        row[2] += total
        row[3] = data_size
    text = [f"used {used} of {size} bytes, {len(entries)} entries", "vendor | name | live | deleted | bytes | data"]
    for (vendor, name), (live, gone, total, data_size) in sorted(rows.items(), key=lambda kv: -kv[1][2]):
        text.append(f"{vendor} | {name} | {live} | {gone} | {total} | {data_size}")
    return "\n".join(text)


if __name__ == "__main__":
    import sys
    for p in sys.argv[1:]:
        print(f"== {p}\n{table(p)}")
