# BezierSurfaces

A software renderer for bicubic Bézier surfaces, written in Rust with `egui`.

<p align="center">
  <img src="docs/light.gif" alt="A light moving along a closed B-spline curve around two Bézier surfaces">
</p>

## Features

- Loading surfaces from a text file and rotating the scene with the mouse
- Adjustable triangulation, with optional mesh and control polygon display
- CPU rasterization: scan-line triangle filling with a Z-buffer
- Per-pixel diffuse and specular lighting with adjustable coefficients
- A solid color or texture and an optional normal map for each surface
- A point light or three RGB spotlights, animated along an editable closed Bézier or B-spline curve

## Running

Requires [Rust](https://rustup.rs) 1.95 or newer.

```bash
cargo run --release
```

## Data

Surface files contain one `x y z` control point per line, 16 points per surface. See `data/surfaces.txt` for an example.
