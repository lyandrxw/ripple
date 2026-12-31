"""Draws Ripple's pointers and packs each into a .cur with several sizes. Run from the art folder."""
import io, math, os, struct
from PIL import Image, ImageDraw, ImageFilter
COLOUR, EDGE = (250, 252, 252, 255), (12, 23, 29, 255); S = 16; N = 32 * S
def shape(parts, edge=1.05, seams=()):
    """parts: (points, radius) on a 32 grid; two points make a rounded bar, more make a rounded area.
    One solid colour, a thin dark outline so it shows on any background, and a faint shadow."""
    def mask(grow):
        o = Image.new('L', (N, N)); d = ImageDraw.Draw(o)
        for p, r in parts:
            q = [(x * S, y * S) for x, y in p]; r = (r + grow) * S
            if len(q) > 2: d.polygon(q, fill=255)
            for a, b in zip(q, q[1:] + (q[:1] if len(q) > 2 else [])):
                t = math.atan2(b[1] - a[1], b[0] - a[0]); nx, ny = -math.sin(t) * r, math.cos(t) * r
                d.polygon([(a[0] + nx, a[1] + ny), (b[0] + nx, b[1] + ny), (b[0] - nx, b[1] - ny), (a[0] - nx, a[1] - ny)], fill=255)
            for x, y in q: d.ellipse([x - r, y - r, x + r, y + r], fill=255)
        return o
    im = Image.new('RGBA', (N, N)); out = mask(edge); sh = Image.new('L', (N, N)); sh.paste(out, (int(.4 * S), int(1.1 * S)))
    im.putalpha(sh.filter(ImageFilter.GaussianBlur(1.1 * S)).point(lambda v: v * 0.38)); im.paste(EDGE, mask=out); im.paste(COLOUR, mask=mask(0)); d = ImageDraw.Draw(im)
    for a, b in seams: d.line([(a[0] * S, a[1] * S), (b[0] * S, b[1] * S)], fill=EDGE, width=int(.85 * S))
    return im
def save(name, im, hot):
    os.makedirs('../assets/cursors', exist_ok=True); sizes = [32, 40, 48, 64, 96]; blobs = []
    for z in sizes:
        b = io.BytesIO(); im.resize((z, z), Image.LANCZOS).save(b, 'PNG'); blobs.append(b.getvalue())
    out = struct.pack('<HHH', 0, 2, len(sizes)); off = 6 + 16 * len(sizes)
    for z, b in zip(sizes, blobs):
        out += struct.pack('<BBBBHHII', z, z, 0, 0, round(hot[0] * z / 32), round(hot[1] * z / 32), len(b), off); off += len(b)
    open(f'../assets/cursors/{name}.cur', 'wb').write(out + b''.join(blobs)); return im
def turn(p, a, c=16):
    a = math.radians(a); return [(c + (x - c) * math.cos(a) - (y - c) * math.sin(a), c + (x - c) * math.sin(a) + (y - c) * math.cos(a)) for x, y in p]
arrow = ([(3.3, 3.3), (20.4, 10.3), (12.7, 12.7), (10.3, 20.4)], 1.15)
hand = [([(13, 5.4), (13, 18)], 1.95), ([(16.9, 12.6), (16.9, 18)], 1.95), ([(20.7, 13.6), (20.7, 18)], 1.9), ([(24.3, 15.2), (24.3, 19)], 1.8), ([(8.2, 16.9), (12.6, 22)], 1.8), ([(12.4, 17.5), (24.7, 18.5), (24.2, 22), (22.6, 26.4), (15, 26.4), (12, 21.8)], 1.4)]
seams = [((14.95, 13.4), (14.95, 18)), ((18.8, 14), (18.8, 18)), ((22.5, 15.2), (22.5, 18.4))]
ring = [(22.6 + 4.3 * math.cos(i * math.pi / 24), 22.6 + 4.3 * math.sin(i * math.pi / 24)) for i in range(49)]
def two(a, w=4.1, y=6):
    """A double-headed arrow turned by a degrees; w is the size of its heads."""
    lines = [((16, y), (16, 32 - y))] + [((16 + i * w, e + j * w), (16, e)) for e, j in ((y, 1), (32 - y, -1)) for i in (-1, 1)]
    return [(turn(l, a), .95) for l in lines]
bars = lambda p: [([a, b], .85) for a, b in zip(p, p[1:])]
all = {'arrow': save('arrow', shape([arrow]), (2, 2)), 'link': save('link', shape(hand, seams=seams), (13, 4)),
  'text': save('text', shape([([(16, 7.4), (16, 24.6)], .7), ([(13.2, 6.4), (16, 7.6)], .7), ([(16, 7.6), (18.8, 6.4)], .7), ([(13.2, 25.6), (16, 24.4)], .7), ([(16, 24.4), (18.8, 25.6)], .7)]), (16, 16)),
  'no': save('no', shape([arrow] + bars(ring) + [([(19.8, 19.8), (25.4, 25.4)], .85)]), (2, 2)), 'move': save('move', shape(two(0, 2.9, 5) + two(90, 2.9, 5)), (16, 16))}
for n, a in [('ns', 0), ('nesw', 45), ('ew', 90), ('nwse', 135)]: all[n] = save(n, shape(two(a)), (16, 16))
if __name__ == '__main__' and os.environ.get('SHEET'):
    o = Image.new('RGB', (9 * 130, 390), (3, 26, 38)); d = ImageDraw.Draw(o); d.rectangle([0, 130, 1170, 260], fill=(250, 250, 250)); d.rectangle([0, 260, 1170, 390], fill=(210, 80, 50))
    for i, im in enumerate(all.values()):
        for r in range(3): a = im.resize((96, 96), Image.LANCZOS); o.paste(a, (8 + 130 * i, 17 + 130 * r), a); b = im.resize((32, 32), Image.LANCZOS); o.paste(b, (98 + 130 * i, 90 + 130 * r), b)
    o.save(os.environ['SHEET'])
