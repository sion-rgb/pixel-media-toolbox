"""Turn the generated PIXIE sheet into transparent, consistently cropped UI sprites."""

from collections import deque
from pathlib import Path

from PIL import Image

ROOT = Path(__file__).resolve().parents[1]
SOURCE = ROOT / "public" / "assistant" / "pixie-sprite-sheet-v1.2.png"
OUTPUT = ROOT / "public" / "assistant"
STATES = (
    "idle",
    "hello",
    "drag-file",
    "thinking",
    "processing",
    "success",
    "error",
    "video",
    "image",
    "audio",
    "pdf",
    "pptx",
    "html",
    "ocr",
    "subtitle",
    "download",
    "workflow",
    "sleep",
    "minimized",
    "neutral",
)


def is_checker_background(pixel: tuple[int, int, int]) -> bool:
    """Match only the connected neutral checkerboard, not cream character details."""
    return min(pixel) >= 238 and max(pixel) - min(pixel) <= 5


def remove_connected_background(image: Image.Image) -> Image.Image:
    rgb = image.convert("RGB")
    width, height = rgb.size
    pixels = rgb.load()
    visited = bytearray(width * height)
    queue: deque[tuple[int, int]] = deque()

    def seed(x: int, y: int) -> None:
        index = y * width + x
        if not visited[index] and is_checker_background(pixels[x, y]):
            visited[index] = 1
            queue.append((x, y))

    for x in range(width):
        seed(x, 0)
        seed(x, height - 1)
    for y in range(height):
        seed(0, y)
        seed(width - 1, y)

    while queue:
        x, y = queue.popleft()
        for nx, ny in ((x - 1, y), (x + 1, y), (x, y - 1), (x, y + 1)):
            if 0 <= nx < width and 0 <= ny < height:
                seed(nx, ny)

    rgba = rgb.convert("RGBA")
    output = rgba.load()
    for y in range(height):
        row = y * width
        for x in range(width):
            if visited[row + x]:
                output[x, y] = (0, 0, 0, 0)
    return rgba


def main() -> None:
    source = Image.open(SOURCE)
    sheet = source.convert("RGBA") if "A" in source.getbands() else remove_connected_background(source)
    sheet.save(OUTPUT / "pixie-sheet-v1.2.png", optimize=True)

    width, height = sheet.size
    x_edges = [round(width * column / 5) for column in range(6)]
    y_edges = [round(height * row / 4) for row in range(5)]
    for index, state in enumerate(STATES):
        row, column = divmod(index, 5)
        sprite = sheet.crop((x_edges[column], y_edges[row], x_edges[column + 1], y_edges[row + 1]))
        side = max(sprite.size)
        square = Image.new("RGBA", (side, side), (0, 0, 0, 0))
        square.alpha_composite(sprite, ((side - sprite.width) // 2, side - sprite.height))
        square.save(OUTPUT / f"pixie-{state}.png", optimize=True)

    alpha = sheet.getchannel("A")
    alpha_min, alpha_max = alpha.getextrema()
    print(f"prepared {len(STATES)} PIXIE states at {sheet.size}; alpha={alpha_min}..{alpha_max}")


if __name__ == "__main__":
    main()
