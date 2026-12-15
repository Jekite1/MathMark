# Mobile

The mobile crate is the thin mobile entrypoint. It launches the shared `mathmark::App` from `src/main.rs`. All views, assets and shared UI live in `packages/mathmark`.

## Features

The crate is built twice with fullstack:
1. Server build with `server` enabled.
2. Client build with `mobile` enabled.

### Serving

Set the target platform to `android` or `ios`:

```bash
dx serve --platform android
```
