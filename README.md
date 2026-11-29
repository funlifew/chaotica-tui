<div align="center">

# ◈ CHAOTICA

**A terminal-native studio for exploring chaotic dynamical systems.**

[![CI & Release](https://github.com/funlifew/chaotica-tui/actions/workflows/ci.yml/badge.svg)](https://github.com/funlifew/chaotica-tui/actions/workflows/ci.yml)
[![Latest release](https://img.shields.io/github/v/release/funlifew/chaotica-tui?color=62e9cf)](https://github.com/funlifew/chaotica-tui/releases/latest)
[![Rust](https://img.shields.io/badge/Rust-2024%20edition-CE422B?logo=rust)](Cargo.toml)
[![License: MIT](https://img.shields.io/badge/License-MIT-62e9cf)](LICENSE)

**12 dynamical systems · 10 complete themes · real-time RK4 · no GUI runtime**

[Download](#download) · [Quick start](#quick-start) · [Controls](#controls) · [Attractor atlas](#attractor-atlas) · [Development](#development)

</div>

![Chaotica's redesigned Lorenz dashboard](docs/media/lorenz.png)

Chaotica turns a terminal into an interactive phase-space laboratory. Rotate
a three-dimensional trajectory, tune the governing parameters, inspect the
equations and live state vector, and watch the geometry evolve. It uses a
high-resolution Unicode Braille canvas instead of a graphical windowing engine.

## Highlights

- **Explore:** Twelve autonomous 3D dynamical systems with individual numerical
  time steps, initial conditions, default parameter sets, and camera presets.
- **Visualize:** Orthographic 3D and XY/XZ/YZ views, smooth orbiting, auto-fit,
  zoom, connected trajectories, age gradients, and adjustable trail windows.
- **Experiment:** Edit parameters live, pause, adjust integration speed,
  reset precisely to the initial condition, and inspect numerical telemetry.
- **Personalize:** Ten full UI themes, including a light palette, a palette
  picker, a system library, focus mode, and adaptive terminal layout.
- **Learn:** A live equation inspector and a documented attractor atlas with
  LaTeX, true application screenshots, animated previews, and MP4 recordings.

## Download

Download the archive matching both your operating system and CPU from
[GitHub Releases](https://github.com/funlifew/chaotica-tui/releases/latest).
Release automation builds and tests each target natively and publishes only
after the extracted executable passes its headless self-test.

> If the latest release or an archive is not yet available, use the source build below. Download links become active after the verified release workflow publishes the assets.

| Platform | Intel / AMD (x86_64) | ARM64 (aarch64) |
| --- | --- | --- |
| Linux (musl) | [tar.gz](https://github.com/funlifew/chaotica-tui/releases/latest/download/chaotica-tui-linux-x86_64.tar.gz) | [tar.gz](https://github.com/funlifew/chaotica-tui/releases/latest/download/chaotica-tui-linux-aarch64.tar.gz) |
| macOS | [Intel tar.gz](https://github.com/funlifew/chaotica-tui/releases/latest/download/chaotica-tui-macos-x86_64.tar.gz) | [Apple Silicon tar.gz](https://github.com/funlifew/chaotica-tui/releases/latest/download/chaotica-tui-macos-aarch64.tar.gz) |
| Windows | [zip](https://github.com/funlifew/chaotica-tui/releases/latest/download/chaotica-tui-windows-x86_64.zip) | [zip](https://github.com/funlifew/chaotica-tui/releases/latest/download/chaotica-tui-windows-aarch64.zip) |

Every archive contains the executable, a quick-start guide, and the MIT
license. Compare the selected file's SHA-256 hash against
[SHA256SUMS](https://github.com/funlifew/chaotica-tui/releases/latest/download/SHA256SUMS)
before running it. Linux and macOS use tar archives (executable permissions
preserved); Windows uses ZIP. The macOS builds are unsigned; if Gatekeeper
blocks a downloaded binary, review and build the source instead.

### Build from source

Use a current stable [Rust toolchain](https://rustup.rs/):

~~~bash
git clone https://github.com/funlifew/chaotica-tui.git
cd chaotica-tui
cargo run --release --locked
~~~

To install locally:

~~~bash
cargo install --path . --locked
chaotica-tui
~~~

## Quick start

Extract the archive and open a terminal in the extracted directory.

~~~bash
# Linux / macOS
./chaotica-tui

# Start directly with a system and palette
./chaotica-tui --system aizawa --theme nebula

# Check every system and theme without opening a terminal dashboard
./chaotica-tui --self-test
~~~

~~~powershell
# Windows PowerShell
.\chaotica-tui.exe
.\chaotica-tui.exe --system rossler --theme ocean
~~~

For a good experience, use a terminal with Unicode Braille glyphs and
RGB color support (for example, Windows Terminal, a modern Linux terminal,
or macOS Terminal/iTerm2) and a monospace font. The minimum window is **56 × 20**;
a window of roughly **120 × 40** or larger shows the complete inspector.
The program is offline and needs no external runtime.

The initial trail is integrated past a short transient so that systems are
visible immediately. Press **R** to return to the catalog's exact initial
state and time zero.

## Controls

| Key | Action |
| --- | --- |
| Tab / Shift+Tab | Next / previous attractor |
| S | Open the system library |
| E | Open the equation inspector |
| Space | Pause / resume |
| R | Reset time and initial state |
| D | Restore default parameters and reset |
| P / Shift+P | Next / previous parameter |
| J / K | Decrease / increase selected parameter |
| [ / ] | Decrease / increase steps per frame |
| , / . | Shorten / lengthen the visible trail |
| Arrow keys | Orbit the camera |
| + / - | Zoom in / out |
| A / C | Toggle automatic rotation / reset camera |
| V | Cycle projections (3D, XY, XZ, YZ) |
| 1 / 2 / 3 / 4 | Select 3D / XY / XZ / YZ directly |
| T / Shift+T | Next / previous color theme |
| L | Open the palette studio |
| G / F / M | Toggle grid / focus / auto-fit |
| H / ? | Open the full command reference |
| Esc / Q | Close an overlay / quit |

In a picker, use ↑/↓ (or K/J), Home/End, Enter and Esc.

### Command-line options

~~~text
chaotica-tui [--system <slug>] [--theme <slug>] [--paused]

--list-systems   List all system slugs
--list-themes    List all palette slugs
--self-test      Run headless integration and rendering checks
--version        Print the version
--help           Show usage
~~~

## Dynamics Studio

| System library | Palette studio |
| :---: | :---: |
| ![System selector](docs/media/system-library.png) | ![Palette selector](docs/media/palette-studio.png) |

| Equation inspector | Compact layout |
| :---: | :---: |
| ![Equation modal](docs/media/equation-inspector.png) | ![Compact terminal](docs/media/compact.png) |

Themes restyle the entire interface, not just the trajectory. Use **T** to
cycle or **L** to choose one directly.

| Theme | Character | Theme | Character |
| --- | --- | --- | --- |
| Aurora | Ink and mint | Nebula | Violet and lilac |
| Solar | Warm amber | Ocean | Deep blue and ice |
| Ember | Coral and burgundy | Matrix | Forest green |
| Arctic | Slate and frost | Sakura | Plum and rose |
| Graphite | Neutral grayscale | Paper | Light ivory and teal |

## Attractor atlas

Each entry includes a rendered application snapshot, an animated GIF preview,
a full-resolution **four-second MP4** clip, the vector field in LaTeX, and the
exact numerical preset used by the application. The recordings are generated
directly from the Rust simulator and its Ratatui terminal cells; the only
post-processing is rasterizing those cells and encoding the media.

The variables are $x(t),y(t),z(t)$, and dots denote time derivatives.
The time step $h$ is fixed for each system. All parameter values below can be
edited in Chaotica (Sprott B exposes the constant forcing as parameter $a$).

<!-- BEGIN GENERATED ATLAS -->

### Lorenz

The classic butterfly: two lobes of convective chaos.

| Phase-space snapshot | Orbit preview (click for MP4) |
| :---: | :---: |
| [![Lorenz dashboard](docs/media/lorenz.png)](docs/media/lorenz.png) | [![Lorenz animated orbit](docs/media/lorenz.gif)](docs/media/lorenz.mp4) |

[Watch MP4](docs/media/lorenz.mp4) · [Full screenshot](docs/media/lorenz.png)

$$
\begin{aligned}
\dot{x}&=\sigma(y-x)\\
\dot{y}&=x(\rho-z)-y\\
\dot{z}&=xy-\beta z
\end{aligned}
$$

**Default parameters:** $\sigma=10,\quad \rho=28,\quad \beta=\frac{8}{3}$

**Initial condition:** $(x_0,y_0,z_0)=(1,1,1)$ · **Step:** $h=0.005$

Launch: `chaotica-tui --system lorenz`

### Rössler

A winding spiral with a nonlinear fold.

| Phase-space snapshot | Orbit preview (click for MP4) |
| :---: | :---: |
| [![Rössler dashboard](docs/media/rossler.png)](docs/media/rossler.png) | [![Rössler animated orbit](docs/media/rossler.gif)](docs/media/rossler.mp4) |

[Watch MP4](docs/media/rossler.mp4) · [Full screenshot](docs/media/rossler.png)

$$
\begin{aligned}
\dot{x}&=-y-z\\
\dot{y}&=x+ay\\
\dot{z}&=b+z(x-c)
\end{aligned}
$$

**Default parameters:** $a=0.2,\quad b=0.2,\quad c=5.7$

**Initial condition:** $(x_0,y_0,z_0)=(0.1,0,0)$ · **Step:** $h=0.02$

Launch: `chaotica-tui --system rossler`

### Thomas

Cyclic sine coupling, with threefold symmetry.

| Phase-space snapshot | Orbit preview (click for MP4) |
| :---: | :---: |
| [![Thomas dashboard](docs/media/thomas.png)](docs/media/thomas.png) | [![Thomas animated orbit](docs/media/thomas.gif)](docs/media/thomas.mp4) |

[Watch MP4](docs/media/thomas.mp4) · [Full screenshot](docs/media/thomas.png)

$$
\begin{aligned}
\dot{x}&=\sin y-bx\\
\dot{y}&=\sin z-by\\
\dot{z}&=\sin x-bz
\end{aligned}
$$

**Default parameters:** $b=0.208186$

**Initial condition:** $(x_0,y_0,z_0)=(1,0.1,0)$ · **Step:** $h=0.03$

Launch: `chaotica-tui --system thomas`

### Aizawa

A rotating shell with a narrow axial funnel.

| Phase-space snapshot | Orbit preview (click for MP4) |
| :---: | :---: |
| [![Aizawa dashboard](docs/media/aizawa.png)](docs/media/aizawa.png) | [![Aizawa animated orbit](docs/media/aizawa.gif)](docs/media/aizawa.mp4) |

[Watch MP4](docs/media/aizawa.mp4) · [Full screenshot](docs/media/aizawa.png)

$$
\begin{aligned}
\dot{x}&=(z-b)x-dy\\
\dot{y}&=dx+(z-b)y\\
\dot{z}&=c+az-\frac{z^3}{3}-(x^2+y^2)(1+ez)+fzx^3
\end{aligned}
$$

**Default parameters:** $a=0.95,\quad b=0.7,\quad c=0.6,\quad d=3.5,\quad e=0.25,\quad f=0.1$

**Initial condition:** $(x_0,y_0,z_0)=(0.1,0,0)$ · **Step:** $h=0.008$

Launch: `chaotica-tui --system aizawa`

### Halvorsen

Three interacting lobes in a cyclic quadratic flow.

| Phase-space snapshot | Orbit preview (click for MP4) |
| :---: | :---: |
| [![Halvorsen dashboard](docs/media/halvorsen.png)](docs/media/halvorsen.png) | [![Halvorsen animated orbit](docs/media/halvorsen.gif)](docs/media/halvorsen.mp4) |

[Watch MP4](docs/media/halvorsen.mp4) · [Full screenshot](docs/media/halvorsen.png)

$$
\begin{aligned}
\dot{x}&=-ax-4y-4z-y^2\\
\dot{y}&=-ay-4z-4x-z^2\\
\dot{z}&=-az-4x-4y-x^2
\end{aligned}
$$

**Default parameters:** $a=1.4$

**Initial condition:** $(x_0,y_0,z_0)=(-5,0,0)$ · **Step:** $h=0.006$

Launch: `chaotica-tui --system halvorsen`

### Chen

A double-scroll flow related to the Lorenz family.

| Phase-space snapshot | Orbit preview (click for MP4) |
| :---: | :---: |
| [![Chen dashboard](docs/media/chen.png)](docs/media/chen.png) | [![Chen animated orbit](docs/media/chen.gif)](docs/media/chen.mp4) |

[Watch MP4](docs/media/chen.mp4) · [Full screenshot](docs/media/chen.png)

$$
\begin{aligned}
\dot{x}&=a(y-x)\\
\dot{y}&=(c-a)x-xz+cy\\
\dot{z}&=xy-bz
\end{aligned}
$$

**Default parameters:** $a=35,\quad b=3,\quad c=28$

**Initial condition:** $(x_0,y_0,z_0)=(1,1,1)$ · **Step:** $h=0.003$

Launch: `chaotica-tui --system chen`

### Lü

A two-scroll system bridging Lorenz and Chen.

| Phase-space snapshot | Orbit preview (click for MP4) |
| :---: | :---: |
| [![Lü dashboard](docs/media/lu.png)](docs/media/lu.png) | [![Lü animated orbit](docs/media/lu.gif)](docs/media/lu.mp4) |

[Watch MP4](docs/media/lu.mp4) · [Full screenshot](docs/media/lu.png)

$$
\begin{aligned}
\dot{x}&=a(y-x)\\
\dot{y}&=cy-xz\\
\dot{z}&=xy-bz
\end{aligned}
$$

**Default parameters:** $a=36,\quad b=3,\quad c=20$

**Initial condition:** $(x_0,y_0,z_0)=(0.4,0.2,0.4)$ · **Step:** $h=0.003$

Launch: `chaotica-tui --system lu`

### Rucklidge

A folded convection flow with two wings.

| Phase-space snapshot | Orbit preview (click for MP4) |
| :---: | :---: |
| [![Rucklidge dashboard](docs/media/rucklidge.png)](docs/media/rucklidge.png) | [![Rucklidge animated orbit](docs/media/rucklidge.gif)](docs/media/rucklidge.mp4) |

[Watch MP4](docs/media/rucklidge.mp4) · [Full screenshot](docs/media/rucklidge.png)

$$
\begin{aligned}
\dot{x}&=-\kappa x+\lambda y-yz\\
\dot{y}&=x\\
\dot{z}&=y^2-z
\end{aligned}
$$

**Default parameters:** $\kappa=2,\quad \lambda=6.7$

**Initial condition:** $(x_0,y_0,z_0)=(1,0,4.5)$ · **Step:** $h=0.015$

Launch: `chaotica-tui --system rucklidge`

### Dadras

A quadratic system with interwoven spiral lobes.

| Phase-space snapshot | Orbit preview (click for MP4) |
| :---: | :---: |
| [![Dadras dashboard](docs/media/dadras.png)](docs/media/dadras.png) | [![Dadras animated orbit](docs/media/dadras.gif)](docs/media/dadras.mp4) |

[Watch MP4](docs/media/dadras.mp4) · [Full screenshot](docs/media/dadras.png)

$$
\begin{aligned}
\dot{x}&=y-ax+byz\\
\dot{y}&=cy+z-xz\\
\dot{z}&=dxy-hz
\end{aligned}
$$

**Default parameters:** $a=3,\quad b=2.7,\quad c=4.7,\quad d=2,\quad h=9$

**Initial condition:** $(x_0,y_0,z_0)=(5,0,-4)$ · **Step:** $h=0.006$

Launch: `chaotica-tui --system dadras`

### Genesio–Tesi

A third-order oscillator with a quadratic feedback term.

| Phase-space snapshot | Orbit preview (click for MP4) |
| :---: | :---: |
| [![Genesio–Tesi dashboard](docs/media/genesio-tesi.png)](docs/media/genesio-tesi.png) | [![Genesio–Tesi animated orbit](docs/media/genesio-tesi.gif)](docs/media/genesio-tesi.mp4) |

[Watch MP4](docs/media/genesio-tesi.mp4) · [Full screenshot](docs/media/genesio-tesi.png)

$$
\begin{aligned}
\dot{x}&=y\\
\dot{y}&=z\\
\dot{z}&=-az-by-cx+x^2
\end{aligned}
$$

**Default parameters:** $a=1.2,\quad b=2.92,\quad c=6$

**Initial condition:** $(x_0,y_0,z_0)=(0.2,-0.3,0.1)$ · **Step:** $h=0.015$

Launch: `chaotica-tui --system genesio-tesi`

### Burke–Shaw

A pair of spirals with strongly coupled coordinates.

| Phase-space snapshot | Orbit preview (click for MP4) |
| :---: | :---: |
| [![Burke–Shaw dashboard](docs/media/burke-shaw.png)](docs/media/burke-shaw.png) | [![Burke–Shaw animated orbit](docs/media/burke-shaw.gif)](docs/media/burke-shaw.mp4) |

[Watch MP4](docs/media/burke-shaw.mp4) · [Full screenshot](docs/media/burke-shaw.png)

$$
\begin{aligned}
\dot{x}&=-\sigma(x+y)\\
\dot{y}&=-y-\sigma xz\\
\dot{z}&=\sigma xy+\nu
\end{aligned}
$$

**Default parameters:** $\sigma=10,\quad \nu=4.272$

**Initial condition:** $(x_0,y_0,z_0)=(0.6,0,0.1)$ · **Step:** $h=0.005$

Launch: `chaotica-tui --system burke-shaw`

### Sprott B

An algebraically simple chaotic flow with five terms.

| Phase-space snapshot | Orbit preview (click for MP4) |
| :---: | :---: |
| [![Sprott B dashboard](docs/media/sprott-b.png)](docs/media/sprott-b.png) | [![Sprott B animated orbit](docs/media/sprott-b.gif)](docs/media/sprott-b.mp4) |

[Watch MP4](docs/media/sprott-b.mp4) · [Full screenshot](docs/media/sprott-b.png)

$$
\begin{aligned}
\dot{x}&=yz\\
\dot{y}&=x-y\\
\dot{z}&=a-xy
\end{aligned}
$$

**Default parameters:** $a=1$

**Initial condition:** $(x_0,y_0,z_0)=(0.1,0,0)$ · **Step:** $h=0.02$

Launch: `chaotica-tui --system sprott-b`

<!-- END GENERATED ATLAS -->

## Numerical method

For an autonomous system $\dot{\mathbf{u}}=F(\mathbf{u})$, Chaotica advances
$\mathbf{u}=(x,y,z)$ with the classical fourth-order Runge–Kutta method:

$$
\begin{aligned}
k_1 &= F(\mathbf{u}_n),\\
k_2 &= F(\mathbf{u}_n+\tfrac{h}{2}k_1),\\
k_3 &= F(\mathbf{u}_n+\tfrac{h}{2}k_2),\\
k_4 &= F(\mathbf{u}_n+h k_3),\\
\mathbf{u}_{n+1} &= \mathbf{u}_n+\tfrac{h}{6}(k_1+2k_2+2k_3+k_4).
\end{aligned}
$$

The integration step is independent of the display frame rate. The camera
projects points orthographically with cached trigonometry, while aspect-aware
viewport fitting and Liang–Barsky clipping keep line segments inside the plot.
The history retains at most 15,000 points; a configurable window displays
2,500–15,000 of the most recent points.

### Scientific references

- Lorenz, E. N. (1963), [Deterministic Nonperiodic Flow](https://doi.org/10.1175/1520-0469(1963)020%3C0130:DNF%3E2.0.CO;2).
- Sprott, J. C. (1994), [Some Simple Chaotic Flows](https://sprott.physics.wisc.edu/pubs/PAPER212.HTM); [Sprott case B equations](https://sprott.physics.wisc.edu/simplest.htm).
- Chen and Lü system definitions and parameters: [Parameter identification of Chen and Lü systems](https://www.sciencedirect.com/science/article/abs/pii/S0960077905011653).
- Dadras & Momeni (2009), [A novel three-dimensional autonomous chaotic system](https://doi.org/10.1016/j.physleta.2009.07.088); [Dadras equation and preset](https://mathworld.wolfram.com/DadrasSystem.html).
- [Rucklidge system and parameter choice](https://elib.dlr.de/205526/1/Steinegger_Joel_20240723.pdf).
- [Genesio–Tesi system equations](https://www.mdpi.com/2504-3110/6/4/221) (integer-order specialization with quadratic coefficient 1).
- [Burke–Shaw system, a Lorenz-type review](https://link.springer.com/article/10.1007/s13540-022-00016-4).
- [Strange attractors and symmetric flows (Sprott)](https://sprott.physics.wisc.edu/pubs/paper317.htm).

**Numerical limitations:** This is an educational fixed-step solver, not a
validated scientific integrator. Chaotic trajectories depend strongly on
initial conditions, floating-point precision, and step size. Finite default
presets in our tests do not constitute a mathematical proof of chaos or
long-time boundedness. Changed parameters can produce equilibrium points,
periodic orbits or divergent solutions; the application pauses when its
divergence guard detects invalid or excessively large states.

## Development

The catalog, simulation, interaction state and rendering are deliberately
separated. Tests are organized by behavior in integration suites.

| Path | Responsibility |
| --- | --- |
| src/physics/attractor.rs, systems.rs | System catalog, vector fields, metadata and presets |
| src/physics/simulation.rs | Numerical integration and trajectory history |
| src/math/ | Vector algebra and RK4 |
| src/render/ | Camera, projections, viewport clipping and full palettes |
| src/ui/ | Dashboard, phase-space plot, inspector and overlays |
| src/app.rs | Keyboard interactions and application state |
| src/terminal.rs, cli.rs | Terminal lifecycle and command-line entry points |
| tests/ | Physics, geometry, dashboard and CLI tests |
| examples/ | Actual terminal capture and atlas generation |
| scripts/ | Media rasterization and README generation |

~~~bash
cargo fmt --all -- --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
cargo run --release --locked -- --self-test
~~~

### Reproduce the gallery

Install Python 3, Pillow, FFmpeg with libx264, and a Unicode monospaced font
(the default renderer uses DejaVu Sans Mono). These are documentation tools,
not application dependencies.

~~~bash
python3 -m pip install Pillow
cargo run --locked --release --example capture -- target/media-capture
python3 scripts/render_media.py
python3 scripts/update_catalog.py
python3 scripts/update_catalog.py --check
~~~

The rasterizer accepts --font and --bold-font paths for other platforms.
To add another system, define its vector field, preset and both equation
representations in the catalog; add a derivative test; regenerate the atlas
and media, then run the test suite.

The [CI & Release workflow](.github/workflows/ci.yml) runs lint, tests,
native target builds, packaging and extracted-binary smoke tests. A new manifest version on the main branch (or a matching version tag) triggers
a release with all six packages and SHA-256 checksums only after the matrix
succeeds. Existing releases are not replaced.

## Built with

[Rust](https://www.rust-lang.org/) · [Ratatui](https://ratatui.rs/) ·
[Crossterm](https://github.com/crossterm-rs/crossterm)

## License

[MIT](LICENSE). See [CHANGELOG.md](CHANGELOG.md) for version history.

<div align="center">

**Explore the order inside chaos.**

</div>
