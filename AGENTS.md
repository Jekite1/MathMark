# AGENTS.md

## Project Overview
MathMark is a clean, high-performance, cross-platform (macOS, Linux, Windows) open-source engineering calculation notebook. Source files use a human-readable `.calc.md` format ideal for Git, combining physical units and formula substitution, native unit-aware reactive tables, declarative engineering plots, and publication-grade export (PDF / LaTeX).

## Core Architectural Principles
1. **Clean, Native Core (No Heavy Monoliths)**: Build a clean, modular Rust core without pulling in heavy external spreadsheet applications. Keep dependencies focused and lightweight.
2. **Zed-Inspired Modularity & Projections**:
   - Organize the codebase into decoupled crates/modules with strict boundaries (buffer/document, parser/AST, units/evaluator, reactive graph, table engine, plot engine, exporters, actions).
   - Separate the raw `.calc.md` text buffer (source of truth for Git) from UI projections (Apple Numbers-style visual pills, interactive grids, inline diagnostics, SVG plots).
   - Route user operations through a unified command/action model so keyboard shortcuts, command palette, and UI controls share the same execution path.
3. **Units & Dimensions as First-Class Citizens**: Enforce physical units and automatic conversions consistently across scalar variables, formula substitutions, table cells/columns, and plot axes. Surface dimensional mismatches clearly at edit time.
4. **Incremental / Reactive Evaluation**: Maintain a dependency graph (DAG) so changing any variable, cell, or range recomputes only affected downstream formulas, table cells, and plot series.
5. **Single Source of Truth for UI & Exporters**:
   - The Rust parser emits structured AST tokens (variables, `@col` / `A2` cell refs, functions, units, operators) so the frontend renders Apple Numbers-style visual pills without duplicating parser logic in TypeScript.
   - The Rust plot engine evaluates series data points and axis metadata so both the interactive SVG UI and Typst PDF exporter render identical vector geometry.
6. **Vertical Slices Over Big-Bang Delivery**: Deliver working end-to-end vertical slices before adding secondary features or polish.

## Tech Stack & Layer Boundaries
- **Core Backend (Rust)**: Modular Cargo workspace (`mathmark-ast`, `mathmark-units`, `mathmark-eval`, `mathmark-table`, `mathmark-plot`, `mathmark-graph`, `mathmark-export`, `mathmark-cli`). Completely decoupled from UI/Tauri so all logic is testable via CLI and automated tests.
- **Desktop Shell & UI**: Tauri + TypeScript (Svelte or React) for cross-platform native performance with fast, expressive UI components:
  - **Sheet View**: Top-to-bottom flowing engineering sheet with switchable modes (Sheet / Source / Split).
  - **Tables & Formula Popover**: Clean spreadsheet-like grid supporting named column refs (`@H`), classic cell coordinates (`A2`), column units, and summary rows; clicking a formula opens a floating Apple Numbers-style popover with colored visual pills.
  - **Plots**: Two-tier syntax (`@plot(...)` one-liners and fenced ```` ```plot ```` blocks) rendered via crisp vector SVG in UI and CeTZ in Typst.
- **Export Targets**: PDF (via Typst with GOST/SP templates) and clean LaTeX (`.tex`).

## Coding & Engineering Standards
- Write idiomatic, modular Rust and TypeScript with explicit error handling (no `.unwrap()` in production code paths).
- Every module must have clear public interfaces and unit/integration tests covering edge cases (unit conversions, dimensional errors, circular dependencies, table column refs, plot series).
- Keep diffs focused and scoped to the current task; do not refactor unrelated modules unless requested.
- Never invent crate APIs, versions, or file paths—verify against actual workspace files or state assumptions explicitly.

## Workflow for AI Agents
- Inspect existing workspace files and module boundaries before making changes.
- Break non-trivial tasks into small, verifiable steps and state the plan briefly before coding.
- After making changes, list modified files, explain key architectural decisions, and specify exact test commands to verify the work.