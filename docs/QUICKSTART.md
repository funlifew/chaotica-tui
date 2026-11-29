# Chaotica — Quick start

Extract the archive into a directory you control, and open a terminal there.

- Linux/macOS: run ./chaotica-tui
- Windows (PowerShell): run .\chaotica-tui.exe

Use a Unicode-capable terminal with color and a monospace font supporting
Braille (preferably true color, at least 56 columns × 20 rows).

- Tab / Shift+Tab: cycle systems
- S: system library; E: equations; L: palette studio
- Space: pause; arrows: camera; +/-: zoom; V: projection
- P / J / K: select and adjust parameters
- H: full command reference; Q: quit

Run the binary with --help, --list-systems, --list-themes or --self-test.
The last command checks all systems and theme rendering without an interactive
terminal. No external runtime or network connection is required.

Full documentation, equations, source, and checksums:
https://github.com/funlifew/chaotica-tui

If a downloaded macOS binary is blocked by Gatekeeper, review the source and
build the project with Cargo rather than weakening system protections.

License: MIT. See LICENSE.
