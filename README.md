# rust-calc

A Rust scientific calculator with a command-line interface, an [axum](https://github.com/tokio-rs/axum) HTTP API, and a TypeScript web frontend. It evaluates one operation at a time using 64-bit floating point. Trigonometric functions take radians.

## CLI

```sh
cargo run -- 2 '^' 10
cargo run -- sqrt 81
cargo run -- cos pi
cargo run -- --help
cargo test
```

## Web app

Build the frontend once, then start the server; it serves the API and the built frontend on http://127.0.0.1:3000.

```sh
cd web && npm install && npm run build && cd ..
cargo run --bin server
```

Set `ADDR` (default `127.0.0.1:3000`) or `STATIC_DIR` (default `web/dist`) to change where it listens or which files it serves.

For frontend development with hot reload, run the server and Vite side by side. Vite proxies `/api` to the server:

```sh
cargo run --bin server   # terminal 1
cd web && npm run dev    # terminal 2
```

### API

`POST /api/calculate` with a whitespace-separated expression:

```sh
curl -X POST localhost:3000/api/calculate \
  -H 'content-type: application/json' \
  -d '{"expression": "2 ^ 10"}'
# {"result":1024.0}
```

Invalid expressions return `400` with `{"error": "..."}`.
