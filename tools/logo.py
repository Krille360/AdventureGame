#!/usr/bin/env python3
"""Makes what the programs carry inside from the logo and the painting behind the menus:

    python3 tools/logo.py LOGO.png PAINTING.png

The logo has to be see-through around the edges. Needs Pillow."""
import struct, sys
from io import BytesIO
from pathlib import Path
from PIL import Image, ImageChops, ImageFilter

OUT = Path(__file__).parent.parent / "game/assets"
EDGE = (36, 10, 46)  # the dark line around the logo


def crest(path):
    """The logo without empty borders, in the middle of a square."""
    i = Image.open(path).convert("RGBA")
    # specks one cannot see would make the empty border part of the picture
    a = i.getchannel("A").point(lambda v: 0 if v < 10 else v)
    i.putalpha(a)
    i = i.crop(a.getbbox())
    n = max(i.size)
    o = Image.new("RGBA", (n, n))
    o.paste(i, ((n - i.width) // 2, (n - i.height) // 2))
    return o


def small(i, n):
    """Smaller, without the colour of what cannot be seen creeping in from the edges."""
    a = i.getchannel("A")
    rgb = [ImageChops.multiply(c, a) for c in i.convert("RGB").split()]
    a, *rgb = [c.resize((n, n), Image.LANCZOS) for c in (a, *rgb)]
    px = [(min(255, r * 255 // v), min(255, g * 255 // v), min(255, b * 255 // v), v) if v else (*EDGE, 0) for r, g, b, v in zip(*[c.get_flattened_data() for c in rgb], a.get_flattened_data())]
    o = Image.new("RGBA", (n, n))
    o.putdata(px)
    if n <= 48:
        s = o.convert("RGB").filter(ImageFilter.UnsharpMask(0.6, 70, 0))
        s.putalpha(a)
        o = s
    return o


def bitmap(i):
    """The way icons were written before they could be PNG files: from the bottom up, with a mask nobody reads."""
    n = i.width
    r, g, b, a = i.transpose(Image.FLIP_TOP_BOTTOM).split()
    return struct.pack("<IiiHHIIiiII", 40, n, n * 2, 1, 32, 0, 0, 0, 0, 0, 0) + Image.merge("RGBA", (b, g, r, a)).tobytes() + bytes((n + 31) // 32 * 4 * n)


def icon(i, sizes):
    l = []
    for n in sizes:
        s = small(i, n)
        if n < 256:
            l.append((n, bitmap(s)))
        else:
            f = BytesIO()
            s.save(f, "PNG", optimize=True)
            l.append((n, f.getvalue()))
    at, head = 6 + 16 * len(l), struct.pack("<HHH", 0, 1, len(l))
    for n, d in l:
        head += struct.pack("<BBBBHHII", n % 256, n % 256, 0, 0, 1, 32, len(d), at)
        at += len(d)
    return head + b"".join(d for _, d in l)


def main(logo, painting):
    c = crest(logo)
    (OUT / "eldoria.ico").write_bytes(icon(c, [16, 20, 24, 32, 40, 48, 64, 128, 256]))
    # the game reads JPEG, which cannot be see-through: how much one sees lies beside the colours
    s = small(c, 512)
    both = Image.new("RGB", (1024, 512), EDGE)
    both.paste(s.convert("RGB"), (0, 0))
    both.paste(Image.merge("RGB", [s.getchannel("A")] * 3), (512, 0))
    both.save(OUT / "logo.jpg", quality=94, subsampling=0, optimize=True)
    Image.open(painting).convert("RGB").save(OUT / "title.jpg", quality=92, subsampling=0, optimize=True)


main(*sys.argv[1:])
