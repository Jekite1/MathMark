# MathMark shared application

This crate contains the entire shared MathMark application: `App`, the router, shared components, views and assets. Platform crates (`web`, `desktop`, `mobile`) are thin entrypoints that launch `mathmark::App`.

```
mathmark/
├─ assets/ # All shared styles, icons and images
└─ src/
   ├─ main.rs # App and Route definitions
   ├─ lib.rs # Library exports used by platform crates
   ├─ views/ # Route views (home, blog)
   └─ echo.rs / hero.rs / navbar.rs # Shared components
```

Platform-specific code should stay in the corresponding platform crate's `main.rs` or dependencies.
