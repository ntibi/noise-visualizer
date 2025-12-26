# noise-visualizer

Interactive noise visualization tool using [noise-rs](https://github.com/Razaekel/noise-rs) and [egui](https://github.com/emilk/egui).

## Features

- **Noise types**: Perlin, Simplex, OpenSimplex, SuperSimplex, Value, Worley
- **Display modes**: 1D graph, 2D grayscale texture
- **FBM parameters**: octaves, lacunarity, persistence
- **Cross-platform**: native (Linux/Windows/macOS) and web (WASM)

## Usage

### Native

```sh
cargo run --release
```

### Web

```sh
# install trunk
cargo install trunk

# add wasm target
rustup target add wasm32-unknown-unknown

# serve at http://127.0.0.1:20153
trunk serve --address 127.0.0.1 --port 20153
```
