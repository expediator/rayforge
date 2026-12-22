# RayForge

A multithreaded path tracer written in Rust.

## Features

- **Materials**: Lambertian (diffuse), Metal (fuzzy reflections), Dielectric (glass/refraction), Emissive (light sources)
- **Physics**: Schlick reflectance approximation, Snell's law refraction, gamma correction
- **Performance**: Rayon-based parallel rendering across all CPU cores
- **Output**: PNG image via the `image` crate

## Build & Run

```bash
cargo run --release
# Output: output.png (800×450, 32 samples/pixel)
```

## Stack

- Rust 2021 edition
- `rayon` — data-parallel rendering
- `image` — PNG output
- `rand` — Monte Carlo sampling

## Scene

5 spheres: ground plane (Lambertian), center glass sphere (Dielectric IOR 1.5), left red sphere (Lambertian), right brushed metal sphere, overhead emissive light source.
