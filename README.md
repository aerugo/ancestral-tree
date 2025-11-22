# Ancestral Tree - 3D Family Tree Visualization Engine

A custom WebGL 3D game engine written in Rust and compiled to WebAssembly that visualizes a family tree growing from a sapling to a full tree with an ethereal, bioluminescent aesthetic.

![Ancestral Tree Preview](preview.png)

## Features

- **Binary Tree Structure**: Family tree visualized as a growing binary tree
- **Parametrized Growth Algorithm**: Fully configurable tree generation
  - Branch angle, length decay, thickness decay
  - Growth speed and animation
  - Maximum depth control
- **Ethereal Visual Style**:
  - Bioluminescent glow effects
  - Animated firefly particle system
  - Post-processing bloom
  - Dynamic lighting
- **Interactive Camera**: Orbit, pan, and zoom controls
- **Real-time Controls**: Adjust all parameters live
- **Multiple Presets**: Ethereal, Elegant, and Dense tree styles

## Technology Stack

- **Rust** - Core engine logic, tree algorithms, mathematics
- **WebAssembly (WASM)** - High-performance browser execution
- **WebGL 2.0** - 3D rendering with custom shaders
- **wasm-bindgen** - Rust/JavaScript interoperability

## Project Structure

```
ancestral-tree/
├── Cargo.toml              # Rust dependencies
├── src/
│   ├── lib.rs              # WASM entry point & engine state
│   ├── math/               # Linear algebra utilities
│   │   ├── vec3.rs         # 3D vectors
│   │   ├── mat4.rs         # 4x4 matrices
│   │   └── quat.rs         # Quaternions
│   ├── tree/               # Tree data structures
│   │   ├── node.rs         # Tree node definition
│   │   ├── growth.rs       # Growth animation
│   │   └── params.rs       # Tree parameters
│   ├── render/             # WebGL rendering
│   │   ├── context.rs      # WebGL context setup
│   │   ├── shaders.rs      # GLSL shader programs
│   │   ├── mesh.rs         # Mesh generation
│   │   ├── camera.rs       # Camera controls
│   │   └── pipeline.rs     # Render pipeline
│   └── effects/            # Visual effects
│       ├── fireflies.rs    # Particle system
│       └── glow.rs         # Bloom post-processing
└── www/                    # Web frontend
    ├── index.html          # Main HTML page
    ├── style.css           # Styling
    └── index.js            # JavaScript bindings
```

## Building

### Prerequisites

1. **Rust** (stable, 1.70+)
   ```bash
   curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
   ```

2. **wasm-pack**
   ```bash
   cargo install wasm-pack
   ```

### Build Steps

```bash
# Clone the repository
cd ancestral-tree

# Build the WASM module
wasm-pack build --target web --out-dir pkg

# Serve locally (requires Python 3)
cd www
python3 -m http.server 8080
```

Then open http://localhost:8080 in your browser.

### Alternative: Using npm

```bash
cd www
npm run build   # Build WASM
npm run serve   # Start server
# Or both:
npm run dev
```

## Usage

### Interactive Controls

- **Mouse Drag**: Rotate camera around the tree
- **Shift + Drag**: Pan camera
- **Mouse Wheel**: Zoom in/out
- **Touch**: Drag to rotate, pinch to zoom (mobile)

### Parameters

| Parameter | Description | Range |
|-----------|-------------|-------|
| Tree Depth | Number of generations | 1-8 |
| Branch Angle | Angle between branches | 15°-75° |
| Length Decay | Branch length reduction per generation | 0.5-0.9 |
| Thickness Decay | Branch thickness reduction per generation | 0.5-0.9 |
| Growth Speed | Animation speed | 0.1-1.0 |
| Glow Intensity | Bioluminescence brightness | 0-3 |
| Fireflies | Number of particles | 0-300 |

### Presets

- **Ethereal**: Tall, mystical tree with bright teal glow
- **Elegant**: Thin, graceful branches with blue glow
- **Dense**: Bushy, compact tree with purple glow

## API Reference

### Rust/WASM API

```rust
// Create engine instance
let engine = AncestralTreeEngine::new("canvas")?;

// Update loop (call each frame)
engine.update(timestamp_ms);

// Input handling
engine.on_mouse_down(x, y);
engine.on_mouse_move(x, y, shift_held);
engine.on_mouse_up();
engine.on_wheel(delta);

// Parameter setters
engine.set_max_depth(6);
engine.set_branch_angle(30.0);  // degrees
engine.set_length_decay(0.75);
engine.set_growth_speed(0.3);
engine.set_glow_color(77, 255, 204);  // RGB 0-255
engine.set_glow_intensity(1.5);
engine.set_firefly_count(100);

// Presets
engine.preset_ethereal();
engine.preset_elegant();
engine.preset_dense();

// Control
engine.reset_growth();
engine.set_auto_rotate(true);
```

## Rendering Pipeline

1. **Scene Pass**: Render tree geometry to offscreen framebuffer
   - Branch meshes with bioluminescent material shader
   - Firefly particles with additive blending

2. **Glow Pass**: Multi-pass Gaussian blur for bloom effect
   - Horizontal blur
   - Vertical blur
   - Multiple iterations for stronger glow

3. **Composite Pass**: Combine scene and glow
   - Apply vignette
   - Color grading
   - Output to screen

## Tree Generation Algorithm

The tree uses an L-system inspired recursive algorithm:

```
1. Start with trunk node at origin, direction UP
2. For each node at depth < max_depth:
   a. Create left child:
      - Rotate direction by +branch_angle around perpendicular axis
      - Apply twist rotation
      - Scale length by length_decay
      - Scale thickness by thickness_decay
   b. Create right child:
      - Mirror rotation (-branch_angle)
      - Opposite twist
3. Animate growth with staggered delays per depth level
```

## Performance Considerations

- Tree mesh is regenerated each frame during growth animation
- Consider reducing mesh resolution for lower-end devices
- Firefly count can be reduced for better performance
- WebGL 2.0 is required for shader features

## Browser Compatibility

- Chrome 56+
- Firefox 51+
- Safari 15+
- Edge 79+

Requires WebGL 2.0 and WebAssembly support.

## License

MIT License - See LICENSE file for details.

## Acknowledgments

- Inspired by generative art and procedural tree algorithms
- Built with the Rust WASM ecosystem
