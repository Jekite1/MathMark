# Web

The web crate is the thin web entrypoint. It launches the shared `mathmark::App` from `src/main.rs`. All views, assets and shared UI live in `packages/mathmark`.

## Features

The crate is built twice with fullstack:
1. Server build with `server` enabled.
2. Client build with `web` enabled.

### Serving

```bash
dx serve
```
