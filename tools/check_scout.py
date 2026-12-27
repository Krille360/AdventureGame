"""Run in Blender on either Scout master to check the editable anatomy."""
from itertools import product

import bmesh
import bpy
import numpy as np


def coordinates(points):
    values = np.empty(3 * len(points), dtype=np.float32)
    points.foreach_get("co", values)
    return values.reshape(-1, 3)


body = bpy.data.objects["Anatomy"]
mesh = body.data
if body.find_armature() != bpy.data.objects["Eldoria"]:
    raise ValueError("Anatomy has lost its rig")
if any(abs(sum(g.weight for g in v.groups) - 1) > 0.0001 for v in mesh.vertices):
    raise ValueError("Anatomy has unbalanced skin weights")

bm = bmesh.new()
bm.from_mesh(mesh)
if not all(e.is_contiguous for e in bm.edges) or not all(v.is_manifold for v in bm.verts):
    raise ValueError("Open seams or inconsistent winding")
bm.free()

mesh.calc_loop_triangles()
indices = np.empty(3 * len(mesh.loop_triangles), dtype=np.int32)
mesh.loop_triangles.foreach_get("vertices", indices)
indices = indices.reshape(-1, 3)


def normals(points):
    a, b, c = points[indices].transpose(1, 0, 2)
    return np.cross(b - a, c - a)


base = coordinates(mesh.vertices)
keys = mesh.shape_keys.key_blocks
if not np.allclose(base, coordinates(keys["Basis"].data), atol=1e-6, rtol=0):
    raise ValueError("Basis no longer matches mesh")
names = ("Ribcage", "Waist", "Hips", "Thigh", "Calf", "Muscle", "Chest", "Seat")
offsets = [coordinates(keys[name].data) - base for name in names]
for name, offset in zip(names, offsets):
    if not np.isfinite(offset).all() or np.max(abs(offset)) < 0.001:
        raise ValueError(f"Invalid target {name}")

reference = normals(base)
limits = [(keys[k].slider_min, keys[k].slider_max) for k in names]
for values in product(*limits):
    points = base + sum(v * d for v, d in zip(values, offsets))
    if ((reference * normals(points)).sum(axis=1) <= 0).any():
        raise ValueError(f"Flipped triangle at {dict(zip(names, values))}")
print(f"Verified {len(base)} vertices and {2 ** len(names)} combinations", flush=True)
