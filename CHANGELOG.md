# Changelog

## 0.2.0 — Dynamics Studio

- Added Lü, Rucklidge, Dadras, Genesio–Tesi, Burke–Shaw and Sprott B to the original six dynamical systems.
- Redesigned the responsive dashboard with a phase-space canvas, equation inspector, parameter editor, state telemetry and view settings.
- Added seven complete themes (ten total), a palette studio, and a system library.
- Added XY, XZ and YZ projections, adjustable visible trail length, reverse cycling and a full command reference.
- Pre-populated default trails after a numerical transient; reset still starts at the original initial condition.
- Centralized vector fields, parameter definitions, mathematical notation and camera presets into a catalog.
- Separated application state, simulation, rendering geometry, terminal I/O and UI widgets; moved tests into integration suites.
- Added a CLI with system/theme presets, catalog commands and a headless self-test.
- Added a reproducible atlas of real screenshots, GIFs, MP4s and LaTeX formulas.
- Added CI and an automated version-aware, checksum-verified release pipeline for Windows, Linux and macOS on x86_64 and ARM64.

## 0.1.0

- Initial six systems, fixed-step RK4 simulation and interactive Braille canvas.
- Three trail palettes, camera controls, responsive dashboard and parameter editing.
