#!/usr/bin/env python3
"""Bakes the first-person arms GLB into holll/assets/arms.bin.

Usage: python3 holll/tools/bake_arms.py path/to/arms_rig.glb

Source model: "PSX First Person Arms" by Drillimpact (CC0).
The layout is documented in docs/holll/anim.md and read by src/anim/asset.rs.
Only the standard library is needed.
"""
import json
import math
import struct
import sys
from pathlib import Path

CLIPS = [  # name, loops
    ("relax", True), ("guard_idle", True), ("finger_gun_idle", True),
    ("finger_gun_fire", False), ("push.R", False), ("push.L", False),
    ("grab.R", False), ("grab.L", False), ("jab.R", False), ("jab.L", False),
]
FPS = 30.0
T_SCALE = 8000.0  # translations fit in +-4 m
COMPONENT = {5120: "b", 5121: "B", 5122: "h", 5123: "H", 5125: "I", 5126: "f"}
WIDTH = {"SCALAR": 1, "VEC2": 2, "VEC3": 3, "VEC4": 4, "MAT4": 16}


def load(path):
    data = Path(path).read_bytes()
    js_len = struct.unpack_from("<I", data, 12)[0]
    js = json.loads(data[20:20 + js_len])
    return js, data[20 + js_len + 8:]


def accessor(js, blob, index):
    a = js["accessors"][index]
    view = js["bufferViews"][a["bufferView"]]
    start = view.get("byteOffset", 0) + a.get("byteOffset", 0)
    n, code = WIDTH[a["type"]], COMPONENT[a["componentType"]]
    size = struct.calcsize(code) * n
    stride = view.get("byteStride") or size
    return [struct.unpack_from("<%d%s" % (n, code), blob, start + i * stride) for i in range(a["count"])]


def quat_from_columns(m):
    """Rotation of a column major 4x4 with unit scale, as x y z w."""
    r = [[m[0], m[4], m[8]], [m[1], m[5], m[9]], [m[2], m[6], m[10]]]
    trace = r[0][0] + r[1][1] + r[2][2]
    if trace > 0:
        s = math.sqrt(trace + 1.0) * 2
        q = [(r[2][1] - r[1][2]) / s, (r[0][2] - r[2][0]) / s, (r[1][0] - r[0][1]) / s, s / 4]
    else:
        i = max(range(3), key=lambda k: r[k][k])
        j, k = (i + 1) % 3, (i + 2) % 3
        s = math.sqrt(1.0 + r[i][i] - r[j][j] - r[k][k]) * 2
        q = [0.0] * 4
        q[i] = s / 4
        q[3] = (r[k][j] - r[j][k]) / s
        q[j] = (r[j][i] + r[i][j]) / s
        q[k] = (r[k][i] + r[i][k]) / s
    length = math.sqrt(sum(v * v for v in q))
    return [v / length for v in q]


def nlerp(a, b, t):
    if sum(x * y for x, y in zip(a, b)) < 0:
        b = [-v for v in b]
    q = [x + (y - x) * t for x, y in zip(a, b)]
    length = math.sqrt(sum(v * v for v in q))
    return [v / length for v in q]


def sample(keys, values, t, rotation):
    if t <= keys[0]:
        return list(values[0])
    if t >= keys[-1]:
        return list(values[-1])
    i = max(k for k in range(len(keys)) if keys[k] <= t)
    f = (t - keys[i]) / (keys[i + 1] - keys[i])
    if rotation:
        return nlerp(list(values[i]), list(values[i + 1]), f)
    return [x + (y - x) * f for x, y in zip(values[i], values[i + 1])]


def main(source):
    js, blob = load(source)
    nodes = js["nodes"]
    parent = {c: i for i, n in enumerate(nodes) for c in n.get("children", [])}
    skin = js["skins"][0]
    prim = js["meshes"][0]["primitives"][0]
    attr = {k: accessor(js, blob, v) for k, v in prim["attributes"].items()}
    indices = [i[0] for i in accessor(js, blob, prim["indices"])]
    inverse = accessor(js, blob, skin["inverseBindMatrices"])

    used = {skin["joints"][j] for js_, ws in zip(attr["JOINTS_0"], attr["WEIGHTS_0"])
            for j, w in zip(js_, ws) if w > 0.001}
    for node in list(used):
        while node in parent and parent[node] in skin["joints"]:
            node = parent[node]
            used.add(node)

    def depth(n):
        return 0 if n not in parent else 1 + depth(parent[n])

    order = sorted(used, key=lambda n: (depth(n), n))
    slot = {node: i for i, node in enumerate(order)}

    camera = next(i for i, n in enumerate(nodes) if n.get("name") == "camera")
    eye = [0.0, 0.0, 0.0]
    node = camera
    while node is not None:
        t = nodes[node].get("translation", [0, 0, 0])
        eye = [e + v for e, v in zip(eye, t)]
        node = parent.get(node)

    out = bytearray(b"HARM" + struct.pack("<H", 1) + struct.pack("<3f", *eye))
    out += struct.pack("<HHIH", len(order), len(attr["POSITION"]), len(indices), len(CLIPS))

    def rest(node):
        n = nodes[node]
        return n.get("translation", [0, 0, 0]), n.get("rotation", [0, 0, 0, 1])

    for node in order:
        name = nodes[node]["name"].encode()
        m = inverse[skin["joints"].index(node)]
        t, r = rest(node)
        out += struct.pack("<B", len(name)) + name
        out += struct.pack("<h", slot.get(parent.get(node), -1))
        out += struct.pack("<3f4f", *t, *r)
        out += struct.pack("<3f4f", m[12], m[13], m[14], *quat_from_columns(m))

    hands = ("hand.", "palm.", "f_", "thumb.")
    for v in range(len(attr["POSITION"])):
        joints = [skin["joints"][j] for j in attr["JOINTS_0"][v]]
        weights = list(attr["WEIGHTS_0"][v])
        coverage = 0.0
        for j, w in zip(joints, weights):
            name = nodes[j]["name"]
            if name.startswith(hands):
                coverage += w
            elif name.startswith("forearm"):
                coverage += w * 0.45
        out += struct.pack("<3f3f2f", *attr["POSITION"][v], *attr["NORMAL"][v], *attr["TEXCOORD_0"][v])
        out += struct.pack("<4B", *[slot.get(j, 0) for j in joints])
        out += struct.pack("<4f", *weights)
        out += struct.pack("<B", min(255, round(coverage * 255)))
    out += struct.pack("<%dH" % len(indices), *indices)

    anims = {a["name"]: a for a in js["animations"]}
    for name, loops in CLIPS:
        anim = anims[name]
        channels = {}
        for c in anim["channels"]:
            s = anim["samplers"][c["sampler"]]
            keys = [k[0] for k in accessor(js, blob, s["input"])]
            channels[(c["target"]["node"], c["target"]["path"])] = (keys, accessor(js, blob, s["output"]))
        duration = max(k[0][-1] for k in channels.values())
        # A looping clip repeats its first pose at the end; keeping it would
        # hold that pose for two frames every cycle, so it is left out.
        frames = round(duration * FPS) + (0 if loops else 1)
        label = name.encode()
        out += struct.pack("<B", len(label)) + label
        out += struct.pack("<HfB", frames, FPS, int(loops))
        for f in range(frames):
            t = f / FPS
            for node in order:
                trans, rot = rest(node)
                if (node, "translation") in channels:
                    trans = sample(*channels[(node, "translation")], t, False)
                if (node, "rotation") in channels:
                    rot = sample(*channels[(node, "rotation")], t, True)
                out += struct.pack("<3h", *[round(v * T_SCALE) for v in trans])
                out += struct.pack("<4h", *[round(max(-1, min(1, v)) * 32767) for v in rot])

    target = Path(__file__).resolve().parent.parent / "assets" / "arms.bin"
    target.write_bytes(out)
    print("wrote %s: %d joints, %d vertices, %d bytes" % (target, len(order), len(attr["POSITION"]), len(out)))


if __name__ == "__main__":
    if len(sys.argv) != 2:
        sys.exit(__doc__)
    main(sys.argv[1])
