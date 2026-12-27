"""Draws the folder icons (T1907). Every straight edge is on a grid of 52 units from 96, a sixteenth of an app's
tile, so that it falls on whole pixels at 16, 48, 64 and 96 (and at 40 on every second line).

    python3 draw.py [--out icons]

The material is that of the app icons (kit/design/app-icons.md): faces lit from above, a side below them, a
soft shadow. The colors of a hue come from the same rule as a tile's."""
import argparse
import math
from dataclasses import dataclass
from pathlib import Path
import re
from xml.etree import ElementTree as ET


PALETTE = {
    # top     middle  bottom  deep1   deep2   deep3   light   pale
    'sky':    '7BD9FE 29C1F9 0A9AD7 0781B4 046893 025073 BBE5FF E8F6FF',
    'blue':   '529CFC 377EF3 2D54D3 2140A8 132B85 071763 D0DEFE EFF3FE',
    'amber':  'FFD754 FDB900 E39A01 C38401 A46E01 865901 F8D9AD FDF2E3',
    'green':  '6CD9AF 31C29A 0C9C83 01816C 016756 004E41 B0EDDC E5F9F3',
    'violet': 'B68EFE A66EE8 8F45C0 74329E 5A207E 410E5F EAD3FE F8F0FE',
    'orange': 'FFB54F F87F21 EE6A1A CC5605 A84500 863501 FED4C0 FEF0EA',
    'slate':  'CCD2D8 B3B9C1 9399A1 7C8187 65696F 505357 DCDEE1 F3F3F4',
}
WHITE = '#FFFFFF'
BLACK = '#000000'
SIZE = 1024
LEFT, RIGHT, MID = 96, 928, 512
TAB, BOTTOM = 200, 824
DEPTH, RELIEF, GLINT = 28, 12, 5
SHAFT_HALF = 56
FULL_LIP, LOW_LIP = 320, 384
INSET = 2
TYPES = ('plain', 'documents', 'downloads', 'projects')


def mix(a, b, part):
    channels = (round((1-part)*int(a[i:i+2], 16) + part*int(b[i:i+2], 16))
                for i in (1, 3, 5))
    return '#' + ''.join(f'{v:02X}' for v in channels)


def number(x):
    return f'{x:.2f}'.rstrip('0').rstrip('.')


def move(d, dx=0, dy=0, sx=1, sy=1, inset=None):
    """Map an absolute path. H and V each carry only one coordinate."""
    def command(match):
        op, values = match.groups()
        def coord(i, n):
            y = op == 'V' or i % 2
            if y:
                return number(float(n)*sy + dy)
            x = float(n)
            return number(x*sx + dx + (inset.get(x,0) if inset else 0))
        return op + ' '.join(coord(i, v) for i, v in enumerate(values.split()))
    return re.sub(r'([MCLHVZ])([^MCLHVZ]*)', command, d)


def corner(x, y, r, u, v):
    """Two cubics between tangent points on the sides of a continuous corner.
    (x,y) is the square corner. u and v point along the two adjacent edges.
    """
    def point(a, b):
        return f'{number(x+r*(a*u[0]+b*v[0]))} {number(y+r*(a*u[1]+b*v[1]))}'
    return ('C' + ' '.join(point(a,b) for a,b in ((.62,0),(.384,.016),(.2,.2))) +
            'C' + ' '.join(point(a,b) for a,b in ((.016,.384),(0,.62),(0,1))))


N, E, S, W = (0,-1), (1,0), (0,1), (-1,0)


def lower(l, r, bottom, radius):
    return (f'V{bottom-radius}' + corner(r,bottom,radius,N,W) +
            f'H{l+radius}' + corner(l,bottom,radius,E,N) + 'Z')


def panel(l, top, r, bottom, radius, base_radius=None):
    return (f'M{l} {top+radius}' + corner(l,top,radius,S,E) +
            f'H{r-radius}' + corner(r,top,radius,W,S) +
            lower(l,r,bottom,base_radius or radius))


def side(d, left, right, depth, extra_edges=()):
    # Shift only shared vertical tangents and their control points.
    inset = {left:INSET, right:-INSET}
    for l,r in extra_edges:
        inset.update({l:INSET, r:-INSET})
    return move(d, dy=depth, inset=inset)


def attrs(**kw):
    return {k.replace('_','-'):str(v) for k,v in kw.items()}


def path(parent, d, fill, role=None, **kw):
    values = {'id':'folder-'+role} if role else {}
    values.update(d=d, fill=fill)
    return ET.SubElement(parent, 'path', values, **attrs(**kw))


def url(role):
    return f'url(#folder-{role})'


CANVAS = dict(x='0', y='0', width='1024', height='1024')


class Drawing:
    def __init__(self, hue):
        self.t, self.m, self.b, self.d1, self.d2, self.d3, self.light, self.pale = (
            '#' + v for v in PALETTE[hue].split())
        self.svg = ET.Element('svg', xmlns='http://www.w3.org/2000/svg',
                              width=str(SIZE), height=str(SIZE), viewBox='0 0 1024 1024')
        self.defs = ET.SubElement(self.svg, 'defs')

    def gradient(self, role, top, bottom, stops):
        name = role+'-paint'
        grad = ET.SubElement(self.defs, 'linearGradient', id='folder-'+name,
                             gradientUnits='userSpaceOnUse', x1='512', x2='512',
                             y1=str(top), y2=str(bottom))
        for pos, color in stops:
            ET.SubElement(grad, 'stop', attrs(offset=pos, stop_color=color))
        return url(name)

    def clip(self, role, d):
        clip = ET.SubElement(self.defs, 'clipPath', id='folder-'+role)
        path(clip, d, WHITE)
        return url(role)

    def minus(self, role, d, hole=''):
        mask = ET.SubElement(self.defs, 'mask', id='folder-'+role, **CANVAS,
                             maskUnits='userSpaceOnUse', maskContentUnits='userSpaceOnUse')
        ET.SubElement(mask, 'rect', **CANVAS, fill=WHITE)
        path(mask, d+hole, BLACK, **({'fill_rule':'evenodd'} if hole else {}))
        return url(role)

    def shadow(self, role, d, color=BLACK, alpha='0.30', dy=10, blur=12,
               clip=None):
        name = role+'-blur'
        effect = ET.SubElement(self.defs, 'filter', id='folder-'+name,
                               filterUnits='userSpaceOnUse', x='32', y='64',
                               width='960', height='896')
        ET.SubElement(effect, 'feGaussianBlur', stdDeviation=str(blur))
        ET.SubElement(effect, 'feOffset', dx='0', dy=str(dy))
        layer = self.svg
        if clip:
            layer = ET.SubElement(layer, 'g', attrs(clip_path=self.clip(role+'-limit', clip)))
        path(layer, d, color, role, fill_opacity=alpha, filter=url(name))

    def face(self, role, d, y0, y1, stops, shine, hole=''):
        # The cut, if any, goes through the paint and its upper highlight.
        layer = self.svg
        if hole:
            layer = ET.SubElement(layer, 'g', mask=self.minus(role+'-cut', hole))
        # Clip the paint and the highlight together, so only one silhouette
        # defines the edge. The luminance mask removes its shifted interior.
        face = ET.SubElement(layer, 'g', attrs(id='folder-'+role,
                             clip_path=self.clip(role+'-outline', d)))
        paint = self.gradient(role, y0, y1, stops)
        ET.SubElement(face, 'rect', **CANVAS, fill=paint)
        name = role+'-highlight'
        rim = self.minus(name+'-mask', move(d, dy=GLINT), move(hole, dy=GLINT))
        ET.SubElement(face, 'rect', **CANVAS, id='folder-'+name, fill=shine, mask=rim)

    def white(self, role, d, top, foot):
        self.face(role, d, top, foot, [(0,WHITE),(1,self.pale)], WHITE)

    def jacket(self, d, top, foot):
        self.face('back',d,top,foot,[(0,mix(self.m,self.b,.55)),(.54,self.d1),(1,self.d3)],
                  mix(self.t,self.light,.4))

    def blue(self, d, top, foot, hole=''):
        self.face('front',d,top,foot,
                  [(0,self.t),(.36,self.m),(1,mix(self.b,self.d1,.3))],
                  self.light, hole)

    def xml(self):
        ET.indent(self.svg, space='  ')
        return ET.tostring(self.svg, encoding='unicode') + '\n'


def turned(points, angle, cx, cy):
    """Points turned about the origin and moved to (cx, cy)."""
    a = math.radians(angle); c, s = math.cos(a), math.sin(a)
    return [(cx + x*c - y*s, cy + x*s + y*c) for x, y in points]


def rounded(points, radii):
    """A closed outline through `points`, each corner rounded by a cubic of its own radius."""
    out, n = [], len(points)
    for i, (x, y) in enumerate(points):
        r = radii[i] if isinstance(radii, (list, tuple)) else radii
        (px, py), (qx, qy) = points[i-1], points[(i+1) % n]
        def toward(tx, ty, d):
            l = math.hypot(tx-x, ty-y); d = min(d, l/2)
            return x + (tx-x)*d/l, y + (ty-y)*d/l
        a, b, a1, b1 = toward(px,py,r), toward(qx,qy,r), toward(px,py,r*.4), toward(qx,qy,r*.4)
        p = lambda t: f'{number(t[0])} {number(t[1])}'
        out.append(('M' if i == 0 else 'L') + p(a) + f'C{p(a1)} {p(b1)} {p(b)}')
    return ''.join(out) + 'Z'


@dataclass(frozen=True)
class Mark:
    shape: str      # its outline
    top: float
    bottom: float
    hole: str = ''  # cut through it


def page(cx, top, w=234, h=312):
    """A written page with its corner cut off; the lines are cut through it."""
    l, r, b = cx-w/2, cx+w/2, top+h
    fold = w/3
    shape = rounded([(l,top),(r-fold,top),(r,top+fold),(r,b),(l,b)], [26,14,14,26,26])
    k = 52
    lines = panel(l+k, b-4*k, r-k, b-3*k, 12) + panel(l+k, b-2*k, r-k-w/5, b-k, 12)
    return Mark(shape, top, b, lines)


def arrow(cx, top, h=284):
    return Mark(move(ARROW, cx, top, sx=.84, sy=h/334), top, top+h)


def hammer(cx, cy, k=1.0, angle=40):
    """A claw hammer. x is across the handle, y down along it: a round-cornered handle, a square face on a
    short neck at the left, a claw that tapers and bends down at the right."""
    pts = [(-41,214),(-41,-58),(-84,-58),(-98,-44),(-152,-44),(-152,-168),(-98,-168),(-84,-154),
           (62,-154),(150,-112),(196,-14),(164,0),(104,-48),(41,-58),(41,214)]
    rad = [26,8,8,8,16,16,8,8,70,70,16,16,50,8,26]
    t = turned([(x*k,y*k) for x,y in pts], angle, cx, cy)
    ys = [y for _, y in t]
    return Mark(rounded(t, [r*k for r in rad]), min(ys), max(ys))


ARROW = (
    'M-40 0H40C52 0 56 4 56 16V140C56 151 64 155 72 147'
    'L121 98C129 90 137 90 145 98L182 135C191 144 191 152 182 161'
    'L17 326C7 336 -7 336 -17 326L-182 161C-191 152 -191 144 -182 135'
    'L-145 98C-137 90 -129 90 -121 98L-72 147C-64 155 -56 151 -56 140'
    'V16C-56 4 -52 0 -40 0Z'
)


def raised(p, m, limit=None):
    """A white mark standing on the front: its shadow, its side, its face. A cut in it shows the front,
    with the side as its inner wall along the top."""
    ground = f'M{LEFT} {TAB}H{RIGHT}V{number(limit)}H{LEFT}Z' if limit else None
    layer = p.svg
    p.shadow('mark-shadow', move(m.shape, dy=RELIEF), p.d3, .42, 9, 11, ground)
    cut = p.minus('mark-side-cut', move(m.hole, dy=RELIEF)) if m.hole else None
    path(layer, move(m.shape, dy=RELIEF), mix(p.light,p.b,.29), 'mark-side', **({'mask':cut} if cut else {}))
    p.face('mark', m.shape, m.top, m.bottom, [(0,WHITE),(1,p.pale)], WHITE, m.hole)


MARKS = {
    'front-tab': {'documents': page(MID, 382, 260, 338), 'downloads': arrow(MID, 408), 'projects': hammer(MID-14, 568, .86)},
    # These stand behind the low front and lose their foot there.
    'pocket': {'documents': page(MID, 304, 312, 364), 'downloads': arrow(MID, 288, 306), 'projects': hammer(MID-24, 474, 1.1, 0)},
}


def front_tab(p, mark, limit):
    """the front cover carries the tab; the back and a sheet show behind its shoulder."""
    lip, foot = 356, BOTTOM-DEPTH
    rear = panel(252, 252, 926, 540, 84)
    paper = panel(300, 304, 876, 540, 40)
    front = ('M96 300' + corner(96,TAB,100,S,E) + 'H424C462 200 482 212 502 242L546 308C567 340 588 356 628 356H832' +
             corner(928,lip,96,W,S) + lower(LEFT,RIGHT,foot,104))
    sole = side(front, LEFT, RIGHT, DEPTH)
    p.shadow('shadow', rear+front+sole)
    p.jacket(rear, 252, 440)
    p.white('paper', paper, 304, lip+20)
    p.shadow('front-shadow', front, p.d3, .46, -5, 12, rear)
    path(p.svg, sole, p.d2, 'front-side')
    p.face('front', front, TAB, foot, [(0,p.t),(.38,p.m),(1,mix(p.b,p.d1,.65))], p.light)
    if mark:
        raised(p, mark, limit)


def pocket(p, mark, limit):
    """a deep back, a low front, and what the folder holds standing between them."""
    lip, foot = 564, BOTTOM-DEPTH
    rear = ('M96 296' + corner(96,TAB,96,S,E) + 'H352C388 200 404 206 424 222L452 243C462 250 472 252 492 252H840')
    rear += corner(928,252,88,W,S) + 'V640L926 670V700H98V670L96 640Z'
    front = panel(LEFT, lip, RIGHT, foot, 84, 104)
    sole = side(front, LEFT, RIGHT, DEPTH)
    p.shadow('shadow', rear+front+sole)
    p.jacket(rear, TAB, lip+80)
    if mark:
        raised(p, mark)
    else:
        p.white('paper', panel(200, 356, 824, 700, 40), 356, lip)
    p.shadow('front-shadow', front, p.d3, .46, -7, 13, rear)
    path(p.svg, sole, p.d2, 'front-side')
    p.blue(front, lip, foot)


IDEAS = {'front-tab': (front_tab, 356), 'pocket': (pocket, None)}

# What is drawn: a folder of pictures, its idea, and the hue of each kind.
SKY = dict.fromkeys(TYPES, 'sky')
LOOKS = {
    'front-tab': ('front-tab', SKY),
    'front-tab-colors': ('front-tab', {'plain': 'sky', 'documents': 'orange', 'downloads': 'green', 'projects': 'violet'}),
    'front-tab-green': ('front-tab', dict.fromkeys(TYPES, 'green')),
    'pocket': ('pocket', SKY),
}


def generate(out):
    for look, (idea, hues) in LOOKS.items():
        build, lip = IDEAS[idea]
        (out/look).mkdir(parents=True, exist_ok=True)
        for kind in TYPES:
            p = Drawing(hues[kind])
            foot = BOTTOM-DEPTH
            # The lowest fifth of the front is kept for a download's progress.
            build(p, MARKS[idea].get(kind), foot-(foot-lip)/5 if lip and kind == 'downloads' else None)
            (out/look/(kind+'.svg')).write_text(p.xml(), encoding='utf-8')


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--out', type=Path, default=Path(__file__).parent/'icons')
    generate(parser.parse_args().out)
