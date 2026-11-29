#!/usr/bin/env python3
"""Rasterize authentic terminal cells to PNG, MP4 and animated GIF previews.

Only the terminal font/cell rasterization happens here. Every frame's UI,
simulation, trajectory, text and color are emitted by Chaotica itself.
Requires Pillow, FFmpeg (with libx264), and a Unicode monospaced font.
"""

from __future__ import annotations

import argparse
import functools
import struct
import subprocess
from pathlib import Path

from PIL import Image, ImageDraw, ImageFont

CELL_W, CELL_H = 9, 18
FPS = 15
DEFAULT_FONT = Path("/usr/share/fonts/truetype/dejavu/DejaVuSansMono.ttf")
DEFAULT_BOLD = Path("/usr/share/fonts/truetype/dejavu/DejaVuSansMono-Bold.ttf")
DOTS = ((0, 0), (0, 1), (0, 2), (1, 0), (1, 1), (1, 2), (0, 3), (1, 3))


class Rasterizer:
    def __init__(self, font: Path, bold: Path):
        self.fonts = (
            ImageFont.truetype(str(font), size=14),
            ImageFont.truetype(str(bold), size=14),
        )

    @functools.lru_cache(maxsize=2048)
    def glyph(self, symbol: str, bold: bool) -> Image.Image:
        mask = Image.new("L", (CELL_W, CELL_H), 0)
        draw = ImageDraw.Draw(mask)

        # Match the terminal cell's 2×4 Braille dot geometry.
        if len(symbol) == 1 and 0x2800 <= ord(symbol) <= 0x28FF:
            bits = ord(symbol) - 0x2800
            for index, (col, row) in enumerate(DOTS):
                if bits & (1 << index):
                    x = (col + 0.5) * CELL_W / 2
                    y = (row + 0.5) * CELL_H / 4
                    draw.ellipse((x - 1.0, y - 1.0, x + 1.0, y + 1.0), fill=255)
        elif symbol in ("─", "━"):
            y = CELL_H // 2
            draw.line((0, y, CELL_W, y), fill=255, width=2 if symbol == "━" else 1)
        elif symbol == "│":
            x = CELL_W // 2
            draw.line((x, 0, x, CELL_H), fill=255)
        elif symbol == "█":
            draw.rectangle((0, 0, CELL_W, CELL_H), fill=255)
        elif symbol in "╭╮╰╯" and len(symbol) == 1:
            # Rounded panel corners, connected to the cell edges.
            x, y = CELL_W // 2, CELL_H // 2
            if symbol == "╭":
                draw.line([(x, CELL_H), (x, y + 2), (x + 2, y), (CELL_W, y)], fill=255)
            elif symbol == "╮":
                draw.line([(0, y), (x - 2, y), (x, y + 2), (x, CELL_H)], fill=255)
            elif symbol == "╰":
                draw.line([(x, 0), (x, y - 2), (x + 2, y), (CELL_W, y)], fill=255)
            else:
                draw.line([(0, y), (x - 2, y), (x, y - 2), (x, 0)], fill=255)
        else:
            font = self.fonts[bold]
            ascent, descent = font.getmetrics()
            baseline = (CELL_H - ascent - descent) / 2 + ascent
            draw.text((CELL_W / 2, baseline), symbol, font=font, anchor="ms", fill=255)
        return mask

    def frame(self, source, width: int, height: int) -> Image.Image:
        image = Image.new("RGB", (width * CELL_W, height * CELL_H))
        for index in range(width * height):
            header = source.read(8)
            if len(header) != 8:
                raise ValueError("truncated capture frame")
            r, g, b, br, bg, bb, bold, length = header
            symbol = source.read(length).decode("utf-8")
            x, y = (index % width) * CELL_W, (index // width) * CELL_H
            box = (x, y, x + CELL_W, y + CELL_H)
            image.paste((br, bg, bb), box)
            if symbol and symbol not in (" ", "\u2800"):
                image.paste((r, g, b), box, self.glyph(symbol, bool(bold)))
        return image


def render_capture(path: Path, output: Path, raster: Rasterizer, screenshots_only: bool) -> None:
    with path.open("rb") as source:
        if source.read(5) != b"CHAO1":
            raise ValueError(f"unsupported capture: {path}")
        width, height, frames = struct.unpack("<HHH", source.read(6))
        screenshot = output / f"{path.stem}.png"
        movie = output / f"{path.stem}.mp4"
        encode = frames > 1 and not screenshots_only
        encoder = None
        if encode:
            encoder = subprocess.Popen(
                [
                    "ffmpeg", "-hide_banner", "-loglevel", "error", "-y",
                    "-f", "rawvideo", "-pix_fmt", "rgb24",
                    "-s", f"{width * CELL_W}x{height * CELL_H}", "-r", str(FPS),
                    "-i", "-", "-an", "-c:v", "libx264", "-preset", "fast",
                    "-crf", "25", "-pix_fmt", "yuv420p", "-movflags", "+faststart",
                    str(movie),
                ],
                stdin=subprocess.PIPE,
            )
        try:
            for index in range(frames if encode else 1):
                image = raster.frame(source, width, height)
                if index == 0:
                    image.save(screenshot, optimize=True)
                if encoder is not None:
                    assert encoder.stdin is not None
                    encoder.stdin.write(image.tobytes())
        finally:
            if encoder is not None:
                assert encoder.stdin is not None
                encoder.stdin.close()
                if encoder.wait() != 0:
                    raise RuntimeError(f"FFmpeg encoding failed: {movie}")
    if encode:
        preview = output / f"{path.stem}.gif"
        subprocess.run(
            [
                "ffmpeg", "-hide_banner", "-loglevel", "error", "-y", "-i", str(movie),
                "-filter_complex", "fps=7,scale=480:-2:flags=lanczos,split[a][b];"
                "[a]palettegen=max_colors=64[p];[b][p]paletteuse=dither=none",
                "-loop", "0", str(preview),
            ],
            check=True,
        )
    print(f"Rendered {path.stem}{' (PNG + MP4 + GIF)' if encode else ' (PNG)'}", flush=True)


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--capture-dir", type=Path, default=Path("target/media-capture"))
    parser.add_argument("--output", type=Path, default=Path("docs/media"))
    parser.add_argument("--font", type=Path, default=DEFAULT_FONT)
    parser.add_argument("--bold-font", type=Path, default=DEFAULT_BOLD)
    parser.add_argument("--only", help="Render a single capture stem")
    parser.add_argument("--screenshots-only", action="store_true")
    args = parser.parse_args()

    args.output.mkdir(parents=True, exist_ok=True)
    files = sorted(args.capture_dir.glob("*.chao"))
    if args.only:
        files = [path for path in files if path.stem == args.only]
    if not files:
        parser.error("No capture files found; run the Rust capture example first.")
    raster = Rasterizer(args.font, args.bold_font)
    for path in files:
        render_capture(path, args.output, raster, args.screenshots_only)


if __name__ == "__main__":
    main()
