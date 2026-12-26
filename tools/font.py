"""Turns Grandstander into assets/font.png (distance fields, so letters stay crisp at any size) and assets/font.json.
Needs: pip install fonttools uharfbuzz scipy pillow. Run: python3 tools/font.py Grandstander[wght].ttf"""
import io, json, sys
import numpy as np
import uharfbuzz as hb
from fontTools.ttLib import TTFont
from fontTools.varLib.instancer import instantiateVariableFont
from PIL import Image, ImageDraw, ImageFont
from scipy.ndimage import distance_transform_edt as edt

CHARS = ''.join(map(chr, range(32, 127))) + '×✓–’…'
EM, PAD, UP = 56, 11, 8  # pixels per em in the picture, room around each letter, and how much larger it is first drawn
WIDE = 2048
faces, x, y, tall, cells = [], 0, 0, 0, []
for weight in (500, 700, 800):
    f = instantiateVariableFont(TTFont(sys.argv[1]), {'wght': weight})
    data = io.BytesIO(); f.save(data); data = data.getvalue()
    cmap, h = f.getBestCmap(), f['hhea']
    chars = [c for c in CHARS if ord(c) in cmap]
    big = ImageFont.truetype(io.BytesIO(data), EM * UP)
    font = hb.Font(hb.Face(data)); upem = f['head'].unitsPerEm
    def run(s):
        b = hb.Buffer(); b.add_str(s); b.guess_segment_properties(); hb.shape(font, b, {'liga': False, 'calt': False}); return b.glyph_positions
    face = {'weight': weight, 'ascent': h.ascent / upem, 'descent': -h.descent / upem, 'glyphs': {}, 'kern': {}}
    for c in chars:
        adv = run(c)[0].x_advance / upem
        l, t, r, b = big.getbbox(c, anchor='ls')
        if r <= l or c == ' ': face['glyphs'][c] = [adv, 0, 0, 0, 0, 0, 0]; continue
        l, t, r, b = l // UP - PAD, t // UP - PAD, -(-r // UP) + PAD, -(-b // UP) + PAD
        w, hh = r - l, b - t
        im = Image.new('L', (w * UP, hh * UP)); ImageDraw.Draw(im).text((-l * UP, -t * UP), c, font=big, fill=255, anchor='ls')
        a = np.asarray(im) > 127
        d = (edt(a) - edt(~a)) / UP  # + inside, in final pixels
        d = d.reshape(hh, UP, w, UP).mean((1, 3))
        if x + w > WIDE: x, y, tall = 0, y + tall, 0
        cells.append((x, y, np.clip(127.5 + d / PAD * 127.5, 0, 255).astype('uint8')))
        face['glyphs'][c] = [adv, x, y, w, hh, l / EM, t / EM]
        x += w; tall = max(tall, hh)
    for a in chars:
        for b in chars:
            k = sum(p.x_advance for p in run(a + b)) / upem - face['glyphs'][a][0] - face['glyphs'][b][0]
            if abs(k) > .002: face['kern'][a + b] = round(k, 4)
    faces.append(face)
im = np.zeros((y + tall, WIDE), 'uint8')
for x, y, c in cells: im[y:y + c.shape[0], x:x + c.shape[1]] = np.maximum(im[y:y + c.shape[0], x:x + c.shape[1]], c)
Image.fromarray(im).save('assets/font.png')
json.dump({'em': EM, 'pad': PAD, 'faces': faces}, open('assets/font.json', 'w'), separators=(',', ':'))
print(im.shape, [len(f['kern']) for f in faces], faces[0]['ascent'], faces[0]['descent'])
