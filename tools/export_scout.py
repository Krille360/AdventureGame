"""Bake the editable Scout into three indexed meshes for Eldoria's --lab."""
from pathlib import Path
import struct
import bpy


def game(p):
    return p.x, p.z, -p.y


def mesh(out, obj, rig):
    if not obj.matrix_world.is_identity or obj.find_armature() != rig:
        raise ValueError(f"{obj.name}: apply transforms and bind to Eldoria")
    m = obj.data
    slots = [rig.data.bones[g.name]["slot"] for g in obj.vertex_groups]
    keys = m.shape_keys.key_blocks
    names = ["Chest", "Waist", "Arms"]
    if obj.name == "Body":
        names.extend(["Jaw", "Lips", "NoseHeight"])
    targets = [keys[k].data for k in names]
    widths = [keys[k].data for k in ("Ribcage", "Hips", "Thigh", "Calf")]
    vertex = struct.Struct(f"<3f{3 * len(names) + len(widths)}h2f13B")
    colour = m.color_attributes["Dye"].data
    uv = m.attributes["Face"].data
    surface = m.attributes["Surface"].data
    part = m.attributes["Part"].data
    covered = m.attributes["Covered"].data
    m.calc_loop_triangles()
    out.extend(struct.pack("<II", len(m.vertices), len(m.loop_triangles)))
    for i, v in enumerate(m.vertices):
        weights = sorted(((g.weight, slots[g.group]) for g in v.groups if g.weight > 0),
                         reverse=True)[:4]
        if not weights:
            raise ValueError(f"{obj.name}: unweighted vertex {i}")
        weights += [(0, 0)] * (4 - len(weights))
        total = sum(w for w, _ in weights)
        packed = [round(w * 255 / total) for w, _ in weights]
        packed[0] += 255 - sum(packed)
        base = keys[0].data[i].co
        # Metres in the basis, signed units of two micrometres in each offset.
        offsets = [round(x * 500000) for key in targets for x in game(key[i].co - base)]
        # These four local controls only change width (Blender X).
        for key in widths:
            delta = key[i].co - base
            if abs(delta.y) > 1e-6 or abs(delta.z) > 1e-6:
                raise ValueError(f"{obj.name}: width targets must follow X")
            offsets.append(round(delta.x * 500000))
        rgb = [round(c * 255) for c in colour[i].color_srgb[:3]]
        out.extend(vertex.pack(*game(base), *offsets, *uv[i].vector[:2],
                               *rgb, surface[i].value, part[i].value | (covered[i].value << 7),
                               *(slot for _, slot in weights), *packed))
    for t in m.loop_triangles:
        out.extend(struct.pack("<3I", *t.vertices))


rig = bpy.data.objects["Eldoria"]
out = bytearray(b"ELD5")
bones = sorted(rig.data.bones, key=lambda bone: bone["slot"])
if [b["slot"] for b in bones] != list(range(27)) or not rig.matrix_world.is_identity:
    raise ValueError("Expected the Eldoria rest skeleton")
for bone in bones:
    out.extend(struct.pack("<3f", *game(bone.head_local)))
for name in ("Body", "Tunic", "Belt"):
    mesh(out, bpy.data.objects[name], rig)
# Ear variants affect only a small patch. Store sparse offsets in millimetres / 100.
keys = bpy.data.objects["Body"].data.shape_keys.key_blocks
for name in ("Elf", "Demon", "Dwarf", "Beast"):
    patch = bytearray()
    for i, (p, q) in enumerate(zip(keys[0].data, keys[name].data)):
        delta = [round(x * 100000) for x in game(q.co - p.co)]
        if any(delta):
            patch.extend(struct.pack("<I3h", i, *delta))
    out.extend(struct.pack("<I", len(patch) // 10))
    out.extend(patch)
Path(bpy.data.filepath).with_suffix(".eld").write_bytes(out)
