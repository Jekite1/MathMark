# Desktop

The desktop crate is the thin desktop entrypoint. It launches the shared `mathmark::App` from `src/main.rs` and keeps desktop-specific configuration (`Dioxus.toml`). All views, assets and shared UI live in `packages/mathmark`.

## Features

The crate is built twice with fullstack:
1. Server build with `server` enabled.
2. Client build with `desktop` enabled.

### Serving

```bash
dx serve
```
