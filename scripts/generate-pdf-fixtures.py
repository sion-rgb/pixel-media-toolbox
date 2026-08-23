"""Generate deterministic PDF Toolbox acceptance fixtures under tmp/pdfs/fixtures."""

from __future__ import annotations

import io
from pathlib import Path

from PIL import Image, ImageDraw
from pypdf import PdfReader, PdfWriter
from reportlab.lib.colors import HexColor
from reportlab.lib.pagesizes import A4
from reportlab.lib.utils import ImageReader
from reportlab.pdfgen import canvas


ROOT = Path(__file__).resolve().parents[1]
OUT = ROOT / "tmp" / "pdfs" / "fixtures"
OUT.mkdir(parents=True, exist_ok=True)


def numbered_pdf(path: Path, pages: int, title: str) -> None:
    pdf = canvas.Canvas(str(path), pagesize=A4, pageCompression=1)
    width, height = A4
    colors = ["#78FFBB", "#83A9FF", "#FFC766", "#FF667A"]
    for page in range(1, pages + 1):
        pdf.setFillColor(HexColor("#0D1016"))
        pdf.rect(0, 0, width, height, fill=1, stroke=0)
        pdf.setFillColor(HexColor(colors[(page - 1) % len(colors)]))
        pdf.rect(40, height - 115, width - 80, 5, fill=1, stroke=0)
        pdf.setFont("Helvetica-Bold", 28)
        pdf.drawString(40, height - 90, title)
        pdf.setFont("Helvetica-Bold", 92)
        pdf.drawCentredString(width / 2, height / 2, str(page))
        pdf.setFont("Helvetica", 12)
        pdf.drawCentredString(width / 2, 42, f"PIXEL MEDIA TOOLBOX PDF ACCEPTANCE - PAGE {page} OF {pages}")
        pdf.showPage()
    pdf.save()


def text_pdf(path: Path, pages: int = 16) -> None:
    pdf = canvas.Canvas(str(path), pagesize=A4, pageCompression=0)
    width, height = A4
    sentence = "Vector text remains selectable after qpdf compression. Pixel Media Toolbox keeps the source document intact."
    for page in range(1, pages + 1):
        pdf.setFont("Helvetica-Bold", 20)
        pdf.drawString(48, height - 60, f"TEXT COMPRESSION FIXTURE - {page:02}")
        pdf.setFont("Helvetica", 9)
        y = height - 90
        for row in range(62):
            pdf.drawString(48, y, f"{row + 1:02}  {sentence}")
            y -= 11
        pdf.showPage()
    pdf.save()


def image_fixture(path: Path, variant: int) -> None:
    width, height = 1800, 1200
    image = Image.new("RGB", (width, height), "#10151d")
    draw = ImageDraw.Draw(image)
    for y in range(height):
        color = ((y * (variant + 3)) % 256, (y * 2 + 70) % 256, (255 - y // 5) % 256)
        draw.line((0, y, width, y), fill=color)
    for index in range(180):
        x = (index * 137 + variant * 91) % width
        y = (index * 83 + variant * 47) % height
        size = 20 + (index * 17) % 120
        draw.rectangle((x, y, min(width - 1, x + size), min(height - 1, y + size)), outline=(255, 255, 255), width=3)
    draw.text((60, 55), f"IMAGE FIXTURE {variant}", fill="white", stroke_width=2, stroke_fill="black")
    image.save(path, "PNG", optimize=False)


def image_heavy_pdf(path: Path, image_paths: list[Path]) -> None:
    pdf = canvas.Canvas(str(path), pagesize=A4, pageCompression=0)
    width, height = A4
    for page in range(1, 7):
        image = Image.open(image_paths[(page - 1) % len(image_paths)])
        buffer = io.BytesIO()
        image.save(buffer, "JPEG", quality=100, subsampling=0)
        buffer.seek(0)
        pdf.drawImage(ImageReader(buffer), 22, 74, width=width - 44, height=height - 130, preserveAspectRatio=False, mask="auto")
        pdf.setFont("Helvetica-Bold", 16)
        pdf.drawString(22, height - 38, f"IMAGE-HEAVY PDF - PAGE {page}")
        pdf.setFont("Helvetica", 10)
        pdf.drawString(22, 38, "Large high-quality JPEG streams for real compression testing")
        pdf.showPage()
    pdf.save()


def encrypted_copy(source: Path, output: Path) -> None:
    reader = PdfReader(str(source))
    writer = PdfWriter()
    writer.clone_document_from_reader(reader)
    writer.encrypt("pixel123", algorithm="AES-256")
    with output.open("wb") as stream:
        writer.write(stream)


def main() -> None:
    numbered_pdf(OUT / "normal-2-pages.pdf", 2, "TWO PAGE FIXTURE")
    numbered_pdf(OUT / "normal-10-pages.pdf", 10, "TEN PAGE FIXTURE")
    text_pdf(OUT / "text-heavy.pdf")
    images = [OUT / "image-a.png", OUT / "image-b.png"]
    image_fixture(images[0], 1)
    image_fixture(images[1], 2)
    image_heavy_pdf(OUT / "image-heavy.pdf", images)
    encrypted_copy(OUT / "normal-2-pages.pdf", OUT / "encrypted-pixel123.pdf")
    data = (OUT / "normal-2-pages.pdf").read_bytes()
    (OUT / "corrupted.pdf").write_bytes(data[: max(500, len(data) // 3)])
    for path in sorted(OUT.iterdir()):
        print(f"{path.name}\t{path.stat().st_size}")


if __name__ == "__main__":
    main()
