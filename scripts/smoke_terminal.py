#!/usr/bin/env python3
"""Exercise an extracted binary in a real Unix pseudo-terminal."""

from __future__ import annotations

import errno
import fcntl
import os
import pty
import select
import signal
import struct
import sys
import termios
import time
from pathlib import Path


def check(binary: Path) -> None:
    pid, fd = pty.fork()
    if pid == 0:
        fcntl.ioctl(0, termios.TIOCSWINSZ, struct.pack("HHHH", 40, 120, 0, 0))
        env = dict(os.environ, TERM="xterm-256color", COLORTERM="truecolor")
        os.execve(str(binary), [str(binary), "--system", "lorenz", "--paused"], env)

    output = bytearray()
    reaped = False

    def read() -> bytes:
        if not select.select([fd], [], [], 0.1)[0]:
            return b""
        try:
            return os.read(fd, 65_536)
        except OSError as error:
            if error.errno == errno.EIO:  # Linux PTY reaches EOF.
                return b""
            raise

    def expect(text: str, start: int = 0) -> None:
        target = text.encode("utf-8")
        deadline = time.monotonic() + 8
        while time.monotonic() < deadline:
            output.extend(read())
            if target in output[start:]:
                return
        raise AssertionError(f"terminal did not display {text!r}")

    def send(keys: bytes) -> int:
        offset = len(output)
        os.write(fd, keys)
        return offset

    try:
        expect("CHAOTICA")
        expect("PHASE SPACE")
        expect("SYSTEM LIBRARY", send(b"s"))
        send(b"\x1b[B\r")  # Select the next system (Rössler).
        expect("EQUATION INSPECTOR", send(b"e"))
        # Closing an overlay and choosing a new palette must not exit.
        send(b"\x1b\r")  # Escape or Enter closes the equation inspector.
        expect("PALETTE STUDIO", send(b"l"))
        send(b"\x1b[B\r")
        send(b"q")

        deadline = time.monotonic() + 8
        while time.monotonic() < deadline:
            output.extend(read())
            child, status = os.waitpid(pid, os.WNOHANG)
            if child:
                reaped = True
                if os.waitstatus_to_exitcode(status) != 0:
                    raise AssertionError("interactive session exited unsuccessfully")
                if b"\x1b[?1049l" not in output:
                    output.extend(read())
                assert b"\x1b[?1049l" in output, "alternate screen was not restored"
                print("Interactive smoke test passed (system/theme pickers, equations, quit, restore).")
                return
        raise AssertionError("interactive session did not exit")
    finally:
        if not reaped:
            try:
                os.kill(pid, signal.SIGTERM)
            except ProcessLookupError:
                pass
            os.waitpid(pid, 0)
        os.close(fd)


if __name__ == "__main__":
    if len(sys.argv) != 2:
        raise SystemExit("Usage: python3 scripts/smoke_terminal.py <executable>")
    check(Path(sys.argv[1]).resolve())
