# plant-base(d)

A small web app to manage a plant collection with scannable labels, built with Rust, `axum`, SQLite (`sqlx`) and `maud`.

![Plant-Base(d): the plant list and a single plant with its label](docs/screenshot.png)

## Setup

You need Rust and _wasm-pack_:

```bash
rustup target add wasm32-unknown-unknown
cargo install wasm-pack
```

First, build the scanner:

```bash
wasm-pack build detector --release --target web --out-dir ../static/detector
```

Then, start the application from the project root:

```bash
cargo run --release
```

You will see where to open the hosted website, usually <http://127.0.0.1:3000>. The database `app.db` is created on first start.

## Usage

The label scanner needs camera access, which browsers only allow on `localhost` or over HTTPS. To use it on a phone, run `tailscale serve 3000`, for example.
