#!/usr/bin/env python3
"""Writes rotated.pdf, rotated-text.pdf and blank.pdf: minimal one-page PDFs with a
correct xref table.

rotated.pdf: MediaBox 200 x 100 with /Rotate 90, so it displays as 100 x 200; a black
rectangle fills the unrotated page's bottom-left quadrant (x 0..100, y 0..50), which the
clockwise rotation puts in the displayed page's top-left quarter (x 0..50, y 0..100).
rotated-text.pdf: the same rotation with two lines of Helvetica text, whose glyphs
advance along the displayed page's y axis.
blank.pdf: an A4 page with no content stream at all.
"""
from pathlib import Path


def write(path, objects):
    out = bytearray(b"%PDF-1.4\n%\xe2\xe3\xcf\xd3\n")
    offsets = []
    for number, body in enumerate(objects, 1):
        offsets.append(len(out))
        out += f"{number} 0 obj\n".encode() + body + b"\nendobj\n"
    xref = len(out)
    out += f"xref\n0 {len(objects) + 1}\n".encode()
    out += b"0000000000 65535 f \n"
    for offset in offsets:
        out += f"{offset:010d} 00000 n \n".encode()
    out += f"trailer\n<< /Size {len(objects) + 1} /Root 1 0 R >>\n".encode()
    out += f"startxref\n{xref}\n%%EOF\n".encode()
    Path(path).write_bytes(out)


def stream(body: bytes) -> bytes:
    return b"<< /Length %d >>\nstream\n" % len(body) + body + b"\nendstream"


content = b"0 g\n0 0 100 50 re\nf\n"
write(
    "rotated.pdf",
    [
        b"<< /Type /Catalog /Pages 2 0 R >>",
        b"<< /Type /Pages /Kids [3 0 R] /Count 1 >>",
        b"<< /Type /Page /Parent 2 0 R /MediaBox [0 0 200 100] /Rotate 90 /Contents 4 0 R >>",
        b"<< /Length %d >>\nstream\n" % len(content) + content + b"endstream",
    ],
)

text_content = b"BT /F1 14 Tf 20 80 Td (rotated one) Tj ET\nBT /F1 14 Tf 20 40 Td (rotated two) Tj ET"
write(
    "rotated-text.pdf",
    [
        b"<< /Type /Catalog /Pages 2 0 R >>",
        b"<< /Type /Pages /Kids [3 0 R] /Count 1 >>",
        b"<< /Type /Page /Parent 2 0 R /MediaBox [0 0 200 100] /Rotate 90 "
        b"/Resources << /Font << /F1 4 0 R >> >> /Contents 5 0 R >>",
        b"<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica >>",
        stream(text_content),
    ],
)

write(
    "blank.pdf",
    [
        b"<< /Type /Catalog /Pages 2 0 R >>",
        b"<< /Type /Pages /Kids [3 0 R] /Count 1 >>",
        b"<< /Type /Page /Parent 2 0 R /MediaBox [0 0 595.276 841.89] >>",
    ],
)
