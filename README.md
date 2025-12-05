# voronoi-rs

A collection of Voronoi algorithm libraries and demo applications written in Rust.

Short description
- Implementations and examples: CVT (Centroidal Voronoi Tessellation), nearest-neighbor search, pathfinding, stippling, texture synthesis, treemaps, mesh generation, and visualization tools.

Getting started

Prerequisites
- Rust toolchain (stable) — install via `rustup`

Build the workspace

```bash
# build all crates in the workspace
cargo build

# run an example app (replace with a crate name)
cargo run -p voronoi_cvt_gui
```

Repository structure

- `voronoi_cvt_gui/` — GUI demo for CVT and visualization
- `voronoi_mesh_generation/` — mesh generation examples
- `voronoi_nn_search/` — nearest-neighbor and spatial hashing
- `voronoi_pathfinding/` — pathfinding using Voronoi decomposition
- `voronoi_stippling/` — image stippling tools
- `voronoi_texture_synthesis/` — texture synthesis demos
- `voronoi_treemap/` — treemap layout and hierarchy tools

License

This repository is licensed under the MIT License. See `LICENSE` for details.

Suggested topics

`rust`, `voronoi`, `computational-geometry`, `delaunay`, `cvt`, `pathfinding`, `visualization`, `graphics`, `algorithms`

Contributing

Contributions are welcome — open issues or submit pull requests for bug fixes, improvements, and new demos.
# Voronoi Projects Workspace

A collection of Rust projects demonstrating various applications of Voronoi diagrams and computational geometry algorithms. This workspace contains multiple GUI applications built with [`egui`](https://crates.io/crates/egui) and [`eframe`](https://crates.io/crates/eframe).

## Projects

### 1. [`voronoi_cvt_gui`](voronoi_cvt_gui/) - Centroidal Voronoi Tessellation
Interactive visualization of Centroidal Voronoi Tessellation (CVT) with smooth animations showing sites moving toward centroids.

**Run:** `cargo run --bin voronoi_cvt_gui`

### 2. [`voronoi_nn_search`](voronoi_nn_search/) - Nearest Neighbor Search
Performance comparison of nearest neighbor search algorithms: Brute Force, Voronoi Diagram, and Spatial Hash.

**Run:** `cargo run --bin voronoi_nn_search`

### 3. [`voronoi_pathfinding`](voronoi_pathfinding/) - Pathfinding Decomposition
Voronoi-based decomposition for efficient pathfinding and navigation mesh generation.

**Run:** `cargo run --bin voronoi_pathfinding`

### 4. [`voronoi_stippling`](voronoi_stippling/) - Image Stippling
Convert images to stipple art using Voronoi-based point distribution and relaxation algorithms.

**Run:** `cargo run --bin voronoi_stippling`

### 5. [`voronoi_texture_synthesis`](voronoi_texture_synthesis/) - Procedural Textures
Generate procedural textures using Voronoi diagrams, Worley noise, and fractal patterns.

**Run:** `cargo run --bin voronoi_texture_synthesis`

### 6. [`voronoi_treemap`](voronoi_treemap/) - Hierarchical Data Visualization
Interactive Voronoi treemap for visualizing hierarchical data with smart labeling and color coding.

**Run:** `cargo run --bin voronoi_treemap`

## Workspace Structure

This is a Cargo workspace that allows building and running all projects from the root directory:

```bash
# Build all projects
cargo build

# Build specific project
cargo build --bin voronoi_cvt_gui

# Run specific project
cargo run --bin voronoi_nn_search

# Run with release optimizations
cargo run --bin voronoi_stippling --release
```

## Common Dependencies

All projects share these common dependencies:
- [`egui`](https://crates.io/crates/egui) - Immediate mode GUI library
- [`eframe`](https://crates.io/crates/eframe) - Framework for egui applications
- [`winit`](https://crates.io/crates/winit) - Window creation and management
- [`glow`](https://crates.io/crates/glow) - OpenGL bindings
- [`rand`](https://crates.io/crates/rand) - Random number generation

## Getting Started

1. **Clone the repository**
   ```bash
   git clone <repository-url>
   cd voronoi_workspace
   ```

2. **Build the workspace**
   ```bash
   cargo build
   ```

3. **Run any application**
   ```bash
   cargo run --bin voronoi_cvt_gui
   ```

4. **Explore individual projects**
   Each project has its own README with detailed usage instructions and technical details.

## Project Architecture

All projects follow a similar modular architecture:
- `src/main.rs` - Application entry point
- `src/app.rs` - Main application logic and GUI state
- `src/ui.rs` - GUI rendering and controls
- Project-specific modules for algorithms and data structures

## Contributing

This workspace is designed for educational and experimental purposes. Feel free to:
- Explore the code to understand Voronoi algorithms
- Modify parameters and experiment with different settings
- Extend existing functionality or add new features
- Use as a reference for your own Voronoi-based projects

## License

All projects in this workspace are open source and available for educational use.