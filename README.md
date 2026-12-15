# Development

MathMark is a single shared application with thin platform entrypoints. The workspace contains a shared `mathmark` crate with all UI, views, routes, assets and styles, platform crates that only launch the shared `App`, and an `api` crate for shared backend logic:

```
packages/
├─ mathmark/ # Shared application: App, routes, views, components, assets
│  ├─ assets/
│  └─ src/
│     ├─ main.rs # Shared App and Route definitions
│     ├─ lib.rs
│     └─ views/ # Shared route views
├─ web/ # Web-specific entrypoint
├─ desktop/ # Desktop-specific entrypoint and Dioxus.toml
├─ mobile/ # Mobile-specific entrypoint
└─ api/ # Shared server functions
```

## Platform crates

Each platform crate contains only the platform entrypoint (`src/main.rs`) and platform-specific configuration/dependencies. The entrypoint launches the shared `mathmark::App`:

```rust
use mathmark::App;

fn main() {
    dioxus::launch(App);
}
```

## Shared application

The `mathmark` crate contains the shared `App` component, router, shared components and views. Assets are also stored in `packages/mathmark/assets` so every platform uses the same resources.

## Shared backend logic

The `api` crate contains shared fullstack server functions. During a `dx serve` build, server functions are collected into the server build and exposed to the client.

### Serving Your App

Navigate to the platform crate of your choice and serve it with `dx serve`:

```bash
cd packages/web
dx serve
```
