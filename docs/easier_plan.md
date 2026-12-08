# Milestone 1 — Easier Extra Feature: Translate Gizmo

## Decision

Of the two candidates (simple physics vs. translate gizmo), the **translate gizmo** is the
easier extra feature for Milestone 1.

Why:

- It reuses the existing unlit mesh pipeline (with a solid-color material) and the camera matrices.
- It is event-driven and deterministic: no iterative solver, no numerical stability, no jitter.
- It needs no angular dynamics, inertia tensors, contact manifolds, or fixed-timestep loop.
- The physics option, even restricted to sphere/polytope, still needs integration, collision
  detection (closest-point / GJK-EPA), a sequential-impulse solver with friction, angular
  dynamics for rolling, and resting-contact handling.

Physics (including the "press a button to start the simulation" behavior) is deferred to a later
milestone.

## Scope

In scope:

- Click a mesh to select it.
- Show a 3-axis translate gizmo at the selected mesh's origin.
- Drag one axis arrow to move the mesh along that axis.

Out of scope:

- Rotate/scale gizmos, snapping, multi-select, undo/redo, local/world toggle.
- Physics, dynamic spawn/despawn.

## Prerequisites (from the base milestone)

- Window + render loop.
- Camera with view/projection matrices and a screen→world ray helper.
- Scene objects with a transform (position/rotation/scale) and a model matrix.
- Unlit mesh pipeline that can also draw a solid color (e.g. a 1×1 white texture or a color
  uniform).
- Mouse position and button events.

## Data

```rust
struct SceneObject { transform: Transform, mesh: MeshHandle, /* ... */ }
struct Selection { selected: Option<ObjectId> }
struct Ray { origin: Vec3, dir: Vec3 }

enum GizmoAxis { X, Y, Z }

struct Gizmo {
    origin: Vec3,
    active: Option<GizmoAxis>,
    drag: Option<DragState>,
}

struct DragState {
    axis: GizmoAxis,
    start_object_pos: Vec3,
    start_t: f32, // parameter of the ray's closest point on the axis at drag start
}
```

## Implementation Steps

1. **Screen ray.** Add `Camera::screen_ray(mouse, viewport) -> Ray`. Convert the mouse to NDC
   (`x = 2*mx/w - 1`, `y = 1 - 2*my/h`), unproject through `inverse(view * projection)` at NDC
   `z = 0` and `z = 1`, divide by `w`, and normalize `far - near`. Handle aspect ratio and
   viewport offset.

2. **Object picking.** `pick_object(scene, ray) -> Option<ObjectId>`:
   - Transform the ray into each object's local space with `inverse(model)`.
   - Broad phase: ray vs. bounding sphere/AABB.
   - Narrow phase: ray vs. triangles (Möller–Trumbore), keep the nearest hit.
   - Precompute AABBs and triangle lists at load (no dynamic spawn).

3. **Selection.** On left mouse down that is not over the gizmo, pick and store the object id;
   clicking empty space clears the selection.

4. **Gizmo geometry.** Build once at startup: three axis handles (thin cylinder shaft + cone head,
   or line segments) along `+X/+Y/+Z` with solid unlit colors (red/green/blue). Keep the gizmo in a
   separate draw list so it is never picked.

5. **Placement and scale.** Each frame, if something is selected, place the gizmo at the object's
   world position. Scale it to a roughly constant screen size:
   `scale ∝ distance(camera, origin) * tan(fov / 2)`. Draw it with depth testing disabled (or
   after a depth clear) so it stays visible over meshes.

6. **Handle hit-testing.** Cast the screen ray and test each axis handle. Simplest robust test:
   closest distance between the ray and the axis segment below a threshold. Choose the nearest axis
   and highlight it.

7. **Drag math.** On mouse down over an axis:
   - Store the axis, the object's start position, and `t0` = parameter of the closest point between
     the ray and the axis line.
   - On mouse move, recompute the ray, get `t1`, and set
     `position = start_object_pos + (t1 - t0) * axis_dir`.
   - Guard against near-parallel rays (axis pointing at the camera) to avoid jumps.
   - Alternative: intersect both rays with a camera-facing plane containing the axis and project
     the delta onto the axis.

8. **Input state machine.** `Idle → Hover(axis) → Dragging(axis)`, driven by mouse move/down/up.
   While dragging, skip picking and keep the selection; release on mouse up.

9. **Update and render.** During drag, update the object's position, recompute its model matrix, and
   render normally. The gizmo follows the object.

10. **Polish (optional).** Hover color change, cursor change, always-on-top rendering.

## Validation

- Click each mesh → gizmo appears at its origin.
- Click empty space → gizmo disappears.
- Drag X/Y/Z → the object moves only along that axis, with no jump at drag start.
- Gizmo keeps a constant screen size as the camera moves (if implemented).
- Gizmo is visible over meshes and cannot itself be selected.
