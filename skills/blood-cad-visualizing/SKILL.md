---
name: blood-cad-visualizing
description: Visualize blood-cad models — photoreal PNG snapshots through SolidCraft CLI or MCP, dependency-free SVG previews from the built-in Blood renderer, four-view SVG sheets, STL export, and inspection/measurement output. Use when asked to view, render, preview or visually check a part or assembly.
---

# Visualizing blood-cad designs

Three independent paths, from highest fidelity to zero dependencies:

| Path | Tool | Output | When |
| --- | --- | --- | --- |
| GPU snapshot | `solidcraft-cli snapshot` or MCP `solidcraft` tools | PNG | best quality, colours, sections, transparency, labels |
| Built-in SVG | `pkg/view` via `--svg` / `--sheet` (`--svg-sheet` alias), or `view.render_*` | SVG (→ PNG with `rsvg-convert`/browser) | no SolidCraft needed, instant, deterministic |
| Mesh | `--stl [path]` / `--3mf [path]` | binary STL / 3MF archive | slicers, external viewers, quick checks |

## 1. Export STEP then snapshot with SolidCraft CLI

```sh
# write a STEP (any cadcli-backed design, generated studio package, or example)
blood run bracket.main -- --step /tmp/bracket.step
blood run gearbox_studio.main -- --kind planetary --export-step /tmp/planetary.step

# headless PNG (SolidCraft 0.77+)
solidcraft-cli snapshot --in /tmp/bracket.step --out /tmp/bracket.png \
    --view iso --no-grid --width 800 --height 800
```

Useful snapshot options: `--view iso|front|back|top|bottom|left|right`, `--camera {target:[x,y,z],yaw,pitch,distance}`
(mm, radians), `--body NAME:opacity=0.4,color=#ff8800` (repeatable), `--section z=27` or
`--section XZ,flip` (cuts the model open), `--transparent`, `--labels bodies`, `--quality fine`.

When the `solidcraft` MCP tools are available, prefer them for interactive iteration:
`mcp__solidcraft__batch` with a script, `mcp__solidcraft__call_command` for one command,
`mcp__solidcraft__measure` / `body_topology` / `inspect_design` for numbers, and
`mcp__solidcraft__screenshot` for images. The `solidcraft-app` skill covers driving the visible
desktop app if the user expects to watch the model update.

From inside a design program, `--png out.png` runs `solidcraft-cli snapshot` for you (requires
`solidcraft-cli` on `PATH`; fails cleanly with a message if missing).

## 2. Built-in Blood SVG renderer (`pkg/view`)

No external tools, pure Blood: tessellates with the kernel and paints flat-shaded polygons.

```sh
blood run bracket.main -- --svg /tmp/bracket.svg --sheet /tmp/bracket-sheet.svg
rsvg-convert -w 600 /tmp/bracket-sheet.svg -o /tmp/bracket-sheet.png   # or open the SVG directly
```

API (`needs { kernel.Solidcore } fails { kernel.Error }`):

```blood
view.render_mesh_svg(mesh, cfg)                     // brep.Mesh -> SVG string
view.render_node_svg(node, cfg, chord_mm)           // brep.SceneNode (tessellates)
view.render_design_svg(design, cfg, chord_mm)       // brep.Design
view.render_design_sheet_svg(design, chord_mm)      // 2x2: iso, front, top, right
view.write_design_svg(design, path, cfg, chord_mm)  // also needs std.sys.Fs
view.write_design_sheet_svg(design, path, chord_mm)
```

`view.ViewConfig.new()` / `.iso()` / `.front()` / `.top()` / `.right()` with
`.with_size(w, h)`, `.with_angles(yaw_deg, pitch_deg)`, `.with_color(geom.Rgb)`; fields
`yaw_deg`, `pitch_deg`, `width`, `height`, `margin`, `background`, `base_color`, `draw_edges`.
Lower `chord_mm` = finer triangles (e.g. `0.1` for photos, `0.5` for quick looks).

## 3. STL and numerical "views"

```sh
blood run flange.main -- --stl /tmp/flange.stl --chord 0.1
blood run bracket.main -- --info            # node count, bounds, volume (raw designs)
blood run flange.main -- --info            # component summary + inspection JSON
blood run flange.main -- --mass            # mass + center of mass
blood run robot_arm.main -- --analyze      # static gravity torques and safety factors
blood run robot_arm.main -- --inspect-json # structured summary of links/joints/BOM
```

Mesh access in code: `brep.Mesh { positions: Vec<f64>, indices: Vec<u32> }` with
`.vertex_count()`, `.triangle_count()`, `.vertex(i)`, `.to_stl_binary(name)` (and
`.to_stl_ascii(name)`, `.to_gltf(name)`, `.to_blender_python(name)`).

## Choosing a view

- **iso** (default): overall shape, feature layout, obvious interferences.
- **top** / **front** / **right**: check symmetry, bolt pattern alignment, hole positions, stack heights.
- **exploded** (`--exploded file.step`): inspect how sub-components assemble along mates.
- **section** (`--section z=…` with SolidCraft): verify internal bores, wall thickness, gear meshing.
- **four-view sheet** (`--sheet` / `--svg-sheet`): fast sanity check of all projections at once.

Always validate what you see with at least one number (volume, bounds, hole count, mass); a
wrong colour or a hidden interior feature is easy to miss in a single render.
