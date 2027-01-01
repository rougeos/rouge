// The construction of each filled twin, from Lucide's own outline geometry (24 grid, 2 px stroke,
// round caps and joins). This file is the editable source; build.mjs turns it into filled paths.
//
// A twin is a list of steps applied in order to an empty shape:
//   fill(d)          add the area inside d and the 2 px stroke along it: the outline's silhouette
//   stroke(d, w)     add d stroked (default 2 px, round caps and joins): kept as a line
//   solid(d)         add the area inside d only (no stroke around it)
//   cut(d, w)        remove d stroked at width w (default GAP): a detail turned into negative space
//   hole(d)          remove the area inside d
//   knock(step, g)   remove the step's footprint grown by g (default KNOCK) on every side, then
//                    add the step: a part that sits inside the fill, separated by a gap
// Paths use Lucide's coordinates, copied from the Lucide version named in the README.

export const GAP = 2;     // width of a detail cut through the fill (24 grid): 1.33 px at 16 px
export const KNOCK = 1.5; // gap around a part knocked out of the fill: 1 px at 16 px

const circle = (cx, cy, r) => `M${cx - r} ${cy}a${r} ${r} 0 1 0 ${2 * r} 0a${r} ${r} 0 1 0 ${-2 * r} 0Z`;
const rect = (x, y, w, h, r = 0) => r
  ? `M${x + r} ${y}h${w - 2 * r}a${r} ${r} 0 0 1 ${r} ${r}v${h - 2 * r}a${r} ${r} 0 0 1 ${-r} ${r}h${-(w - 2 * r)}a${r} ${r} 0 0 1 ${-r} ${-r}v${-(h - 2 * r)}a${r} ${r} 0 0 1 ${r} ${-r}Z`
  : `M${x} ${y}h${w}v${h}h${-w}Z`;
export const shapes = { circle, rect };

const fill = (d) => ({ op: 'fill', d });
const stroke = (d, w) => ({ op: 'stroke', d, w });
const solid = (d) => ({ op: 'solid', d });
const cut = (d, w) => ({ op: 'cut', d, w });
const hole = (d) => ({ op: 'hole', d });
const knock = (step, g) => ({ op: 'knock', step, g });

const FILE = 'M6 22a2 2 0 0 1-2-2V4a2 2 0 0 1 2-2h8a2.4 2.4 0 0 1 1.704.706l3.588 3.588A2.4 2.4 0 0 1 20 8v12a2 2 0 0 1-2 2z';
const SPEAKER = 'M11 4.702a.705.705 0 0 0-1.203-.498L6.413 7.587A1.4 1.4 0 0 1 5.416 8H3a1 1 0 0 0-1 1v6a1 1 0 0 0 1 1h2.416a1.4 1.4 0 0 1 .997.413l3.383 3.384A.705.705 0 0 0 11 19.298z';
const FOLD = 'M14 2v5a1 1 0 0 0 1 1h5';

// note: a sentence for the page where the twin needed a judgement call.
export const twins = {
  folder: { lucide: 'folder', steps: [fill('M20 20a2 2 0 0 0 2-2V8a2 2 0 0 0-2-2h-7.9a2 2 0 0 1-1.69-.9L9.6 3.9A2 2 0 0 0 7.93 3H4a2 2 0 0 0-2 2v13a2 2 0 0 0 2 2Z')] },
  'folder-open': {
    lucide: 'folder-open',
    note: 'The back and the front flap are filled as two parts, split by a gap along the flap\'s edge, widened to 2 (1.33 px at 16 px) so it stays open at 14 px.',
    steps: [
      fill('M4 20a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2h3.9a2 2 0 0 1 1.69.9l.81 1.2a2 2 0 0 0 1.67.9H18a2 2 0 0 1 2 2v2H9.24a2 2 0 0 0-1.74 1.1L4 20Z'),
      knock(fill('M9.24 10H20a2 2 0 0 1 1.94 2.5l-1.54 6a2 2 0 0 1-1.95 1.5H4l3.5-8.9A2 2 0 0 1 9.24 10Z'), 2),
    ],
  },
  file: { lucide: 'file', note: 'The folded corner becomes a gap.', steps: [fill(FILE), cut(FOLD)] },
  'file-text': { lucide: 'file-text', steps: [fill(FILE), cut(FOLD), cut('M10 9H8m8 4H8m8 4H8')] },
  image: {
    lucide: 'image', note: 'The sun becomes a hole and the hill a cut line.',
    steps: [fill(rect(3, 3, 18, 18, 2)), hole(circle(9, 9, 2)), cut('m21 15l-3.086-3.086a2 2 0 0 0-2.828 0L6 21')],
  },
  search: { lucide: 'search', note: 'The lens is filled; the handle stays a stroke.', steps: [fill(circle(11, 11, 8)), stroke('m21 21l-4.34-4.34')] },
  settings: {
    lucide: 'settings',
    steps: [fill('M9.671 4.136a2.34 2.34 0 0 1 4.659 0a2.34 2.34 0 0 0 3.319 1.915a2.34 2.34 0 0 1 2.33 4.033a2.34 2.34 0 0 0 0 3.831a2.34 2.34 0 0 1-2.33 4.033a2.34 2.34 0 0 0-3.319 1.915a2.34 2.34 0 0 1-4.659 0a2.34 2.34 0 0 0-3.32-1.915a2.34 2.34 0 0 1-2.33-4.033a2.34 2.34 0 0 0 0-3.831A2.34 2.34 0 0 1 6.35 6.051a2.34 2.34 0 0 0 3.319-1.915Z'), hole(circle(12, 12, 3))],
  },
  trash: {
    lucide: 'trash-2', note: 'The body is filled; the lid and handle stay strokes.',
    steps: [fill('M19 6v14a2 2 0 0 1-2 2H7a2 2 0 0 1-2-2V6Z'), stroke('M3 6h18M8 6V4a2 2 0 0 1 2-2h4a2 2 0 0 1 2 2v2'), cut('M10 11v6m4-6v6')],
  },
  edit: {
    lucide: 'pencil',
    steps: [fill('M21.174 6.812a1 1 0 0 0-3.986-3.987L3.842 16.174a2 2 0 0 0-.5.83l-1.321 4.352a.5.5 0 0 0 .623.622l4.353-1.32a2 2 0 0 0 .83-.497z'), cut('M15 5l4 4')],
  },
  copy: {
    lucide: 'copy', note: 'Redrawn (2026-12-16, the owner\'s choice): both sheets are filled, the one behind as an L around the front sheet with the knock gap (1.5) between them. The first version kept the sheet behind as a 2-unit stroke, 1.17 px at 14 px, which scale 1 draws grey.',
    steps: [solid('M4 1H14A3 3 0 0 1 17 4V5.5H10A4.5 4.5 0 0 0 5.5 10V17H4A3 3 0 0 1 1 14V4A3 3 0 0 1 4 1Z'), solid(rect(7, 7, 16, 16, 3))],
  },
  share: {
    lucide: 'share', note: 'The tray is filled and the arrow stands in a slot cut into it. Redrawn (2026-12-16, the owner\'s choice): the slot is 6 units wide, so the gap each side of the shaft is 2 units (1.17 px at 14 px); the first version knocked the arrow out with a 1.5 gap (0.88 px, a grey smear at scale 1).',
    steps: [solid('M4 11H9V15A3 3 0 0 0 15 15V11H20A1 1 0 0 1 21 12V20A3 3 0 0 1 18 23H6A3 3 0 0 1 3 20V12A1 1 0 0 1 4 11Z'), stroke('M12 2v13'), stroke('m16 6l-4-4l-4 4')],
  },
  star: { lucide: 'star', steps: [fill('M11.525 2.295a.53.53 0 0 1 .95 0l2.31 4.679a2.12 2.12 0 0 0 1.595 1.16l5.166.756a.53.53 0 0 1 .294.904l-3.736 3.638a2.12 2.12 0 0 0-.611 1.878l.882 5.14a.53.53 0 0 1-.771.56l-4.618-2.428a2.12 2.12 0 0 0-1.973 0L6.396 21.01a.53.53 0 0 1-.77-.56l.881-5.139a2.12 2.12 0 0 0-.611-1.879L2.16 9.795a.53.53 0 0 1 .294-.906l5.165-.755a2.12 2.12 0 0 0 1.597-1.16z')] },
  heart: { lucide: 'heart', steps: [fill('M2 9.5a5.5 5.5 0 0 1 9.591-3.676a.56.56 0 0 0 .818 0A5.49 5.49 0 0 1 22 9.5c0 2.29-1.5 4-3 5.5l-5.492 5.313a2 2 0 0 1-3 .019L5 15c-1.5-1.5-3-3.2-3-5.5')] },
  bell: {
    lucide: 'bell', note: 'The clapper becomes a solid half disc.',
    steps: [fill('M3.262 15.326A1 1 0 0 0 4 17h16a1 1 0 0 0 .74-1.673C19.41 13.956 18 12.499 18 8A6 6 0 0 0 6 8c0 4.499-1.411 5.956-2.738 7.326Z'), fill('M10.268 21a2 2 0 0 0 3.464 0Z')],
  },
  user: { lucide: 'user', steps: [fill(circle(12, 7, 4)), fill('M19 21v-2a4 4 0 0 0-4-4H9a4 4 0 0 0-4 4v2Z')] },
  users: {
    lucide: 'users', note: 'The person behind is a whole filled figure with the person in front knocked out of it, so a clear gap separates the two at 14 and 16 px.',
    steps: [
      fill(circle(15, 7, 4)), fill('M22 21v-2a4 4 0 0 0-3-3.87V21Z'),
      knock(fill(circle(9, 7, 4))), knock(fill('M16 21v-2a4 4 0 0 0-4-4H6a4 4 0 0 0-4 4v2Z')),
    ],
  },
  lock: {
    lucide: 'lock', note: 'A keyhole is added as a cut; Lucide\'s outline has none.',
    steps: [fill(rect(3, 11, 18, 11, 2)), stroke('M7 11V7a5 5 0 0 1 10 0v4'), cut('M12 15.5v2')],
  },
  home: {
    lucide: 'house', note: 'The door becomes an opening cut up from the bottom.',
    steps: [fill('M3 10a2 2 0 0 1 .709-1.528l7-6a2 2 0 0 1 2.582 0l7 6A2 2 0 0 1 21 10v9a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2z'), cut('M12 15v9', 4)],
  },
  calendar: {
    lucide: 'calendar', note: 'The header line becomes a gap. Redrawn (2026-12-16, the owner\'s choice): the box starts at 4 instead of 2 (18 tall, 20 wide), so the rings stand 3 units clear above it (1.75 px at 14 px); in the first version they showed only as 1-unit bumps (0.58 px, invisible at scale 1).',
    steps: [solid('M5 4H19A3 3 0 0 1 22 7V8.5H2V7A3 3 0 0 1 5 4Z M2 10.5H22V19A3 3 0 0 1 19 22H5A3 3 0 0 1 2 19Z'), solid('M8 1A1 1 0 0 1 9 2V5H7V2A1 1 0 0 1 8 1Z M16 1A1 1 0 0 1 17 2V5H15V2A1 1 0 0 1 16 1Z')],
  },
  clock: { lucide: 'clock', steps: [fill(circle(12, 12, 10)), cut('M12 6v6l4 2')] },
  play: { lucide: 'play', steps: [fill('M5 5a2 2 0 0 1 3.008-1.728l11.997 6.998a2 2 0 0 1 .003 3.458l-12 7A2 2 0 0 1 5 19z')] },
  pause: { lucide: 'pause', steps: [fill(rect(14, 3, 5, 18, 1)), fill(rect(5, 3, 5, 18, 1))] },
  mic: {
    lucide: 'mic', note: 'The capsule is filled; the stand stays a stroke.',
    steps: [fill(rect(9, 2, 6, 13, 3)), stroke('M12 19v3m7-12v2a7 7 0 0 1-14 0v-2')],
  },
  send: {
    lucide: 'send',
    steps: [fill('M10.03 15.76a3 3 0 0 0-1.8-1.8l-5.71-2.08a1 1 0 0 1 .1-1.8l17-7a1 1 0 0 1 1.3 1.3l-7 17a1 1 0 0 1-1.86-.04z'), cut('M20.7 3.3L9.34 14.66')],
  },
  chat: { lucide: 'message-circle', steps: [fill('M2.992 16.342a2 2 0 0 1 .094 1.167l-1.065 3.29a1 1 0 0 0 1.236 1.168l3.413-.998a2 2 0 0 1 1.099.092a10 10 0 1 0-4.777-4.719')] },
  sidebar: {
    lucide: 'panel-left', note: 'Filled whole, with the divider as a cut, like every other framed icon; the side the panel is on still shows. (The first draft filled only the panel, which read as a different icon.)',
    steps: [fill(rect(3, 3, 18, 18, 2)), cut('M9 3v18')],
  },
  window: {
    lucide: 'app-window', note: 'Filled whole, with the title bar\'s line and its two dividers as cuts of the full gap width, stopped short of the top edge (the first draft\'s thinner dividers closed up at 16 px; filling only the bar made it the lightest twin).',
    steps: [fill(rect(2, 4, 20, 16, 2)), cut('M2 8h20'), cut('M14 6v2m4-2v2')],
  },
  terminal: { lucide: 'square-terminal', steps: [fill(rect(3, 3, 18, 18, 2)), cut('m7 11l2-2l-2-2m4 6h4')] },
  battery: {
    lucide: 'battery-full', note: 'The charge bars are dropped: a full battery is a solid body.',
    steps: [fill(rect(2, 6, 16, 12, 2)), stroke('M22 14v-4')],
  },
  volume: {
    lucide: 'volume-2', note: 'The speaker is filled; the waves stay strokes.',
    steps: [fill(SPEAKER), stroke('M16 9a5 5 0 0 1 0 6m3.364 3.364a9 9 0 0 0 0-12.728')],
  },
  sun: {
    lucide: 'sun', note: 'The disc is filled; the rays stay strokes.',
    steps: [fill(circle(12, 12, 4)), stroke('M12 2v2m0 16v2M4.93 4.93l1.41 1.41m11.32 11.32l1.41 1.41M2 12h2m16 0h2M6.34 17.66l-1.41 1.41M19.07 4.93l-1.41 1.41')],
  },
  moon: { lucide: 'moon', steps: [fill('M20.985 12.486a9 9 0 1 1-9.473-9.472c.405-.022.617.46.402.803a6 6 0 0 0 8.268 8.268c.344-.215.825-.004.803.401')] },
  eye: {
    lucide: 'eye', note: 'The pupil is kept solid inside a ring cut through the filled eye; it is drawn slightly smaller than the outline\'s so the ring fits.',
    steps: [fill('M2.062 12.348a1 1 0 0 1 0-.696a10.75 10.75 0 0 1 19.876 0a1 1 0 0 1 0 .696a10.75 10.75 0 0 1-19.876 0'), hole(circle(12, 12, 4.25)), solid(circle(12, 12, 2.75))],
  },
  filter: { lucide: 'funnel', steps: [fill('M10 20a1 1 0 0 0 .553.895l2 1A1 1 0 0 0 14 21v-7a2 2 0 0 1 .517-1.341L21.74 4.67A1 1 0 0 0 21 3H3a1 1 0 0 0-.742 1.67l7.225 7.989A2 2 0 0 1 10 14z')] },
  info: { lucide: 'info', steps: [fill(circle(12, 12, 10)), cut('M12 16v-4m0-4h.01')] },
  warning: { lucide: 'triangle-alert', steps: [fill('m21.73 18l-8-14a2 2 0 0 0-3.48 0l-8 14A2 2 0 0 0 4 21h16a2 2 0 0 0 1.73-3'), cut('M12 9v4m0 4h.01')] },

  // Second batch: the shapes among the icons the reference app uses (Lucide 1.92.0), keyed by
  // Lucide name. Interior lines that run to the outline's edge are cut short of it, 2 units inside
  // the edge's centre line, so a rim as wide as a stroke keeps the silhouette whole ("rim" below).
  ...batch2(),
};

function batch2() {
  const FOLDER = 'M20 20a2 2 0 0 0 2-2V8a2 2 0 0 0-2-2h-7.9a2 2 0 0 1-1.69-.9L9.6 3.9A2 2 0 0 0 7.93 3H4a2 2 0 0 0-2 2v13a2 2 0 0 0 2 2Z';
  const HEX = 'M21 8a2 2 0 0 0-1-1.73l-7-4a2 2 0 0 0-2 0l-7 4A2 2 0 0 0 3 8v8a2 2 0 0 0 1 1.73l7 4a2 2 0 0 0 2 0l7-4A2 2 0 0 0 21 16Z';
  const SQUARE = rect(3, 3, 18, 18, 2);
  const MSG_SQUARE = 'M22 17a2 2 0 0 1-2 2H6.828a2 2 0 0 0-1.414.586l-2.202 2.202A.71.71 0 0 1 2 21.286V5a2 2 0 0 1 2-2h16a2 2 0 0 1 2 2z';
  const PHONE = 'M13.832 16.568a1 1 0 0 0 1.213-.303l.355-.465A2 2 0 0 1 17 15h3a2 2 0 0 1 2 2v3a2 2 0 0 1-2 2A18 18 0 0 1 2 4a2 2 0 0 1 2-2h3a2 2 0 0 1 2 2v3a2 2 0 0 1-.8 1.6l-.468.351a1 1 0 0 0-.292 1.233a14 14 0 0 0 6.392 6.384';
  const LID = rect(2, 3, 20, 5, 1);
  const BODY = 'M4 8v11a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2V8Z';
  // A shape's area with its stroke, removed: a filled part turned into negative space.
  const holeAll = (d) => [hole(d), cut(d, W2)];
  const W2 = 2;
  return {
    archive: { lucide: 'archive', note: 'The lid and the box are split by a gap; the slot is a cut.', steps: [fill(LID), fill(BODY), cut('M0 8h24'), cut('M10 12h4')] },
    'archive-arrow-up': {
      lucide: 'archive-arrow-up', note: 'The box is filled whole and the arrow is cut through it, leaving by the bottom edge as the outline\'s arrow does.',
      steps: [fill(LID), fill(BODY), cut('M0 8h24'), cut('M12 13v10'), cut('m9 16l3-3l3 3')],
    },
    'book-bookmark': {
      lucide: 'book-bookmark', note: 'The cover is filled and the ribbon is cut out of it, open at the top; the pages stay an outline under the cover.',
      steps: [fill('M4 19.5v-15A2.5 2.5 0 0 1 6.5 2H19a1 1 0 0 1 1 1v14H6.5A2.5 2.5 0 0 0 4 19.5Z'), stroke('M4 19.5v-15A2.5 2.5 0 0 1 6.5 2H19a1 1 0 0 1 1 1v18a1 1 0 0 1-1 1H6.5a1 1 0 0 1 0-5H20'),
        hole('M10 0v9.751a.25.25 0 0 0 .407.195l2.28-1.834a.5.5 0 0 1 .627 0l2.28 1.834A.25.25 0 0 0 16 9.751V0Z')],
    },
    bot: { lucide: 'bot', note: 'The head is filled and the eyes are cuts; antenna and ears stay strokes.', steps: [fill(rect(4, 8, 16, 12, 2)), stroke('M12 8V4H8M2 14h2m16 0h2'), cut('M15 13v2M9 13v2')] },
    'bot-message-square': {
      lucide: 'bot-message-square',
      steps: [fill('M20 16a2 2 0 0 1-2 2H8.828a2 2 0 0 0-1.414.586l-2.202 2.202A.71.71 0 0 1 4 20.286V8a2 2 0 0 1 2-2h12a2 2 0 0 1 2 2z'), stroke('M12 6V2H8M2 12h2m16 0h2'), cut('M15 11v2M9 11v2')],
    },
    box: { lucide: 'box', note: 'The three faces are filled; the edges between them are cuts stopped at a rim.', steps: [fill(HEX), cut('M5.03 8l6.97 4l6.97-4M12 12v8')] },
    boxes: {
      lucide: 'boxes', note: 'Three solid cubes split by cuts along their shared edges; the faces inside each cube are not drawn, they clog at 16 px.',
      steps: [
        fill('M2.97 12.92A2 2 0 0 0 2 14.63v3.24a2 2 0 0 0 .97 1.71l3 1.8a2 2 0 0 0 2.06 0L12 19v-5.5l-5-3z'),
        fill('M12 13.5V19l3.97 2.38a2 2 0 0 0 2.06 0l3-1.8a2 2 0 0 0 .97-1.71v-3.24a2 2 0 0 0-.97-1.71L17 10.5z'),
        fill('M7.97 4.42A2 2 0 0 0 7 6.13v4.37l5 3 5-3V6.13a2 2 0 0 0-.97-1.71l-3-1.8a2 2 0 0 0-2.06 0z'),
        cut('M5.3 9.5L12 13.5l6.7-4M12 13.5v6'),
      ],
    },
    briefcase: {
      lucide: 'briefcase', note: 'The case is filled and the straps are cuts stopped at a rim; the handle stays a stroke.',
      steps: [fill(rect(2, 6, 20, 14, 2)), stroke('M16 6V4a2 2 0 0 0-2-2h-4a2 2 0 0 0-2 2v2'), cut('M8 8v10m8-10v10')],
    },
    camera: {
      lucide: 'camera', note: 'The lens is a ring cut through the body around a solid centre, as for the eye.',
      steps: [fill('M13.997 4a2 2 0 0 1 1.76 1.05l.486.9A2 2 0 0 0 18.003 7H20a2 2 0 0 1 2 2v9a2 2 0 0 1-2 2H4a2 2 0 0 1-2-2V9a2 2 0 0 1 2-2h1.997a2 2 0 0 0 1.759-1.048l.489-.904A2 2 0 0 1 10.004 4z'), hole(circle(12, 13, 4)), solid(circle(12, 13, 2))],
    },
    'circle-arrow-up': { lucide: 'circle-arrow-up', steps: [fill(circle(12, 12, 10)), cut('m16 12l-4-4l-4 4M12 16V8')] },
    'circle-check': { lucide: 'circle-check', steps: [fill(circle(12, 12, 10)), cut('m16 9l-5.5 5.5L8 12')] },
    'circle-exclamation-point': { lucide: 'circle-exclamation-point', steps: [fill(circle(12, 12, 10)), cut('M12 8v4m0 4h.01')] },
    cloud: { lucide: 'cloud', steps: [fill('M17.5 19H9a7 7 0 1 1 6.71-9h1.79a4.5 4.5 0 1 1 0 9')] },
    container: {
      lucide: 'container', note: 'Filled whole; its edges and ribs are cuts stopped at a rim.',
      steps: [fill('M22 7.7c0-.6-.4-1.2-.8-1.5l-6.3-3.9a1.72 1.72 0 0 0-1.7 0l-10.3 6c-.5.2-.9.8-.9 1.4v6.6c0 .5.4 1.2.8 1.5l6.3 3.9a1.72 1.72 0 0 0 1.7 0l10.3-6c.5-.3.9-1 .9-1.5Z'),
        cut('M10 19.9V14L3.8 10.15M10 14l10.17-5.9M14 17.6v-5.9m4 3.6V9.4')],
    },
    cookie: {
      lucide: 'cookie', note: 'The chips are holes; the crumbs outside the bite stay dots.',
      steps: [fill('M11.496 2c.324-.016.558.292.529.615a4 4 0 0 0 4.235 4.368a.713.713 0 0 1 .758.757a4 4 0 0 0 4.366 4.237c.323-.03.63.204.614.527a10 10 0 0 1-2.915 6.566A1 1 0 1 1 4.93 4.918A10 10 0 0 1 11.496 2'),
        cut('M11 17h.01M12 12h.01M16 16h.01M7 14h.01M9 8h.01', 2.5), stroke('M16 3h.01M21 4h.01M21 8h.01')],
    },
    'credit-card': { lucide: 'credit-card', note: 'The stripe is a cut stopped at a rim.', steps: [fill(rect(2, 5, 20, 14, 2)), cut('M4 10h16'), cut('M6 14h2')] },
    crosshair: { lucide: 'crosshair', note: 'The ticks are cut into the disc from its edge.', steps: [fill(circle(12, 12, 10)), cut('M24 12h-6M6 12H0M12 6V0m0 24v-6')] },
    earth: {
      lucide: 'earth', note: 'The disc is filled and the coastlines are cuts.',
      steps: [fill(circle(12, 12, 10)), cut('M21.54 15H17a2 2 0 0 0-2 2v4.54M7 3.34V5a3 3 0 0 0 3 3a2 2 0 0 1 2 2c0 1.1.9 2 2 2a2 2 0 0 0 2-2c0-1.1.9-2 2-2h3.17M11 21.95V18a2 2 0 0 0-2-2a2 2 0 0 1-2-2v-1a2 2 0 0 0-2-2H2.05')],
    },
    'folder-code': { lucide: 'folder-code', steps: [fill(FOLDER), cut('M10 10.5L8 13l2 2.5m4-5l2 2.5l-2 2.5')] },
    'folder-git-2': {
      lucide: 'folder-git-2', note: 'The folder is filled whole and the graph, drawn as in the outline with ring nodes, is knocked out of it.',
      steps: [fill(FOLDER), knock(stroke('M18 19a5 5 0 0 1-5-5v8')), knock(stroke(circle(13, 12, 2))), knock(stroke(circle(20, 19, 2)))],
    },
    'folder-plus': { lucide: 'folder-plus', steps: [fill(FOLDER), cut('M12 10v6M9 13h6')] },
    'git-branch': { lucide: 'git-branch', note: 'The nodes are solid; the branch lines stay strokes.', steps: [stroke('M15 6a9 9 0 0 0-9 9V3'), fill(circle(18, 6, 3)), fill(circle(6, 18, 3))] },
    'git-fork': { lucide: 'git-fork', steps: [stroke('M18 9v2c0 .6-.4 1-1 1H7c-.6 0-1-.4-1-1V9M12 12v3'), fill(circle(12, 18, 3)), fill(circle(6, 6, 3)), fill(circle(18, 6, 3))] },
    'git-merge': { lucide: 'git-merge', steps: [stroke('M6 21V9a9 9 0 0 0 9 9'), fill(circle(18, 18, 3)), fill(circle(6, 6, 3))] },
    'git-pull-request': { lucide: 'git-pull-request', steps: [stroke('M13 6h3a2 2 0 0 1 2 2v7M6 9v12'), fill(circle(18, 18, 3)), fill(circle(6, 6, 3))] },
    globe: {
      lucide: 'globe', note: 'The disc is filled and the meridian and equator are cuts.',
      steps: [fill(circle(12, 12, 10)), cut('M12 2a14.5 14.5 0 0 0 0 20a14.5 14.5 0 0 0 0-20M2 12h20')],
    },
    hexagon: { lucide: 'hexagon', steps: [fill(HEX)] },
    'image-down': {
      lucide: 'image-down', note: 'As the image twin, with the sun\'s hole as large as the outline\'s sun so it stays open at 16 px; the arrow is knocked out of the corner.',
      steps: [fill(rect(3, 3, 18, 18, 2)), hole(circle(9, 9, 2.75)), cut('m21 15l-3.1-3.1a2 2 0 0 0-2.814.014L6 21'), knock(stroke('m14 19l3 3v-5.5m0 5.5l3-3'))],
    },
    'key-round': {
      lucide: 'key-round', note: 'The key is filled and the dot in its bow is a hole.',
      steps: [fill('M2.586 17.414A2 2 0 0 0 2 18.828V21a1 1 0 0 0 1 1h3a1 1 0 0 0 1-1v-1a1 1 0 0 1 1-1h1a1 1 0 0 0 1-1v-1a1 1 0 0 1 1-1h.172a2 2 0 0 0 1.414-.586l.814-.814a6.5 6.5 0 1 0-4-4z'), hole(circle(16.5, 7.5, 1.5))],
    },
    layers: {
      lucide: 'layers', note: 'The top sheet is filled; the sheets below stay strokes.',
      steps: [fill('M12.83 2.18a2 2 0 0 0-1.66 0L2.6 6.08a1 1 0 0 0 0 1.83l8.58 3.91a2 2 0 0 0 1.66 0l8.58-3.9a1 1 0 0 0 0-1.83z'),
        stroke('M2 12a1 1 0 0 0 .58.91l8.6 3.91a2 2 0 0 0 1.65 0l8.58-3.9A1 1 0 0 0 22 12M2 17a1 1 0 0 0 .58.91l8.6 3.91a2 2 0 0 0 1.65 0l8.58-3.9A1 1 0 0 0 22 17')],
    },
    'layout-grid': { lucide: 'layout-grid', steps: [fill(rect(3, 3, 7, 7, 1)), fill(rect(14, 3, 7, 7, 1)), fill(rect(14, 14, 7, 7, 1)), fill(rect(3, 14, 7, 7, 1))] },
    'library-big': {
      lucide: 'library-big', note: 'The two upright books are split by a cut; the leaning book is knocked out where it touches them.',
      steps: [fill(rect(3, 3, 8, 18, 1)), cut('M7 0v24'), knock(fill('M20.4 18.9c.2.5-.1 1.1-.6 1.3l-1.9.7c-.5.2-1.1-.1-1.3-.6L11.1 5.1c-.2-.5.1-1.1.6-1.3l1.9-.7c.5-.2 1.1.1 1.3.6Z'))],
    },
    'locate-fixed': {
      lucide: 'locate-fixed', note: 'The ring is a filled disc with a ring cut around a solid centre; the ticks stay strokes.',
      steps: [fill(circle(12, 12, 7)), stroke('M2 12h3m14 0h3M12 2v3m0 14v3'), hole(circle(12, 12, 4)), solid(circle(12, 12, 2))],
    },
    'message-square': { lucide: 'message-square', steps: [fill(MSG_SQUARE)] },
    'message-square-heart': {
      lucide: 'message-square-heart', note: 'The heart is cut out of the bubble whole.',
      steps: [fill(MSG_SQUARE), ...holeAll('M7.5 9.5c0 .687.265 1.383.697 1.844l3.009 3.264a1.14 1.14 0 0 0 .407.314a1 1 0 0 0 .783-.004a1.14 1.14 0 0 0 .398-.31l3.008-3.264A2.77 2.77 0 0 0 16.5 9.5A2.5 2.5 0 0 0 12 8a2.5 2.5 0 0 0-4.5 1.5')],
    },
    package: {
      lucide: 'package', note: 'As the box, with the band across the lid as a cut too.',
      steps: [fill(HEX), cut('M5.03 8l6.97 4l6.97-4M12 12v8M9.24 5.26l7.26 4.16')],
    },
    'panel-left-open': { lucide: 'panel-left-open', steps: [fill(SQUARE), cut('M9 3v18'), cut('m14 9l3 3l-3 3')] },
    'panel-right': { lucide: 'panel-right', steps: [fill(SQUARE), cut('M15 3v18')] },
    'panel-right-open': { lucide: 'panel-right-open', steps: [fill(SQUARE), cut('M15 3v18'), cut('m10 15l-3-3l3-3')] },
    'panels-top-left': { lucide: 'panels-top-left', steps: [fill(SQUARE), cut('M3 9h18M9 21V9')] },
    phone: { lucide: 'phone', steps: [fill(PHONE)] },
    'phone-forwarded': { lucide: 'phone-forwarded', note: 'The handset is filled; the arrow, outside it, stays a stroke.', steps: [fill(PHONE), stroke('M14 6h8m-4-4l4 4l-4 4')] },
    pipette: {
      lucide: 'pipette', note: 'The bulb and the tube are filled as two parts split by a gap; the drop stays a stroke.',
      steps: [fill('M12 9l-8.414 8.414A2 2 0 0 0 3 18.828v1.344a2 2 0 0 1-.586 1.414A2 2 0 0 1 3.828 21h1.344a2 2 0 0 0 1.414-.586L15 12Z'),
        knock(fill('m18 9l.4.4a1 1 0 1 1-3 3l-3.8-3.8a1 1 0 1 1 3-3l.4.4l3.4-3.4a1 1 0 1 1 3 3z')), stroke('m2 22l.414-.414')],
    },
    plug: { lucide: 'plug', note: 'The body is filled; the prongs and the cord stay strokes.', steps: [fill('M17 8a1 1 0 0 1 1 1v4a4 4 0 0 1-4 4h-4a4 4 0 0 1-4-4V9a1 1 0 0 1 1-1z'), stroke('M12 22v-5M15 8V2M9 8V2')] },
    quote: {
      lucide: 'quote',
      steps: [fill('M16 3a2 2 0 0 0-2 2v6a2 2 0 0 0 2 2a1 1 0 0 1 1 1v1a2 2 0 0 1-2 2a1 1 0 0 0-1 1v2a1 1 0 0 0 1 1a6 6 0 0 0 6-6V5a2 2 0 0 0-2-2z'),
        fill('M5 3a2 2 0 0 0-2 2v6a2 2 0 0 0 2 2a1 1 0 0 1 1 1v1a2 2 0 0 1-2 2a1 1 0 0 0-1 1v2a1 1 0 0 0 1 1a6 6 0 0 0 6-6V5a2 2 0 0 0-2-2z')],
    },
    rocket: {
      lucide: 'rocket', note: 'Body, fins and flame are filled; the fins are split from the body by cuts along their joins, and the flame by a gap.',
      steps: [fill('M9 12a22 22 0 0 1 2-3.95A12.88 12.88 0 0 1 22 2c0 2.72-.78 7.5-6 11a22.4 22.4 0 0 1-4 2z'),
        fill('M12 15v5s3.03-.55 4-2c1.08-1.62 0-5 0-5Z'), fill('M9 12H4s.55-3.03 2-4c1.62-1.08 5 .05 5 .05Z'),
        cut('M9 12a22 22 0 0 1 2-3.95M16 13a22.4 22.4 0 0 1-4 2'),
        knock(fill('M4.5 16.5c-1.5 1.26-2 5-2 5s3.74-.5 5-2c.71-.84.7-2.13-.09-2.91a2.18 2.18 0 0 0-2.91-.09'))],
    },
    ruler: {
      lucide: 'ruler', note: 'The ticks are cut into the ruler from its edge.',
      steps: [fill('M21.3 15.3a2.4 2.4 0 0 1 0 3.4l-2.6 2.6a2.4 2.4 0 0 1-3.4 0L2.7 8.7a2.41 2.41 0 0 1 0-3.4l2.6-2.6a2.41 2.41 0 0 1 3.4 0Z'),
        cut('m14.5 12.5l3-3m-6 0l3-3m-6 0l3-3m6 12l3-3')],
    },
    shapes: { lucide: 'shapes', steps: [fill('M8.3 10a.7.7 0 0 1-.626-1.079L11.4 3a.7.7 0 0 1 1.198-.043L16.3 8.9a.7.7 0 0 1-.572 1.1Z'), fill(rect(3, 14, 7, 7, 1)), fill(circle(17.5, 17.5, 3.5))] },
    'skip-back': { lucide: 'skip-back', steps: [fill('M17.971 4.285A2 2 0 0 1 21 6v12a2 2 0 0 1-3.029 1.715l-9.997-5.998a2 2 0 0 1-.003-3.432z'), stroke('M3 20V4')] },
    'skip-forward': { lucide: 'skip-forward', steps: [fill('M6.029 4.285A2 2 0 0 0 3 6v12a2 2 0 0 0 3.029 1.715l9.997-5.998a2 2 0 0 0 .003-3.432z'), stroke('M21 4v16')] },
    sparkles: {
      lucide: 'sparkles', note: 'The star and the dot are filled; the small plus stays a stroke.',
      steps: [fill('M11.017 2.814a1 1 0 0 1 1.966 0l1.051 5.558a2 2 0 0 0 1.594 1.594l5.558 1.051a1 1 0 0 1 0 1.966l-5.558 1.051a2 2 0 0 0-1.594 1.594l-1.051 5.558a1 1 0 0 1-1.966 0l-1.051-5.558a2 2 0 0 0-1.594-1.594l-5.558-1.051a1 1 0 0 1 0-1.966l5.558-1.051a2 2 0 0 0 1.594-1.594z'),
        fill(circle(4, 20, 2)), stroke('M20 2v4m2-2h-4')],
    },
    square: { lucide: 'square', steps: [fill(SQUARE)] },
    'square-mouse-pointer': {
      lucide: 'square-mouse-pointer', note: 'The square is filled whole and the pointer is knocked out of its corner.',
      steps: [fill(SQUARE), knock(fill('M12.034 12.681a.498.498 0 0 1 .647-.647l9 3.5a.5.5 0 0 1-.033.943l-3.444 1.068a1 1 0 0 0-.66.66l-1.067 3.443a.5.5 0 0 1-.943.033z'))],
    },
    'square-pen': {
      lucide: 'square-pen', note: 'The square is filled whole and the pen is knocked out of its corner.',
      steps: [fill(SQUARE), knock(fill('M18.375 2.625a1 1 0 0 1 3 3l-9.013 9.014a2 2 0 0 1-.853.505l-2.873.84a.5.5 0 0 1-.62-.62l.84-2.873a2 2 0 0 1 .506-.852z'))],
    },
    'square-plus': { lucide: 'square-plus', steps: [fill(SQUARE), cut('M8 12h8M12 8v8')] },
    'square-stack': {
      lucide: 'square-stack', note: 'As the first version of copy: the front square is filled and the two behind stay strokes, kept clear of it by a gap.',
      steps: [stroke('M4 10c-1.1 0-2-.9-2-2V4c0-1.1.9-2 2-2h4c1.1 0 2 .9 2 2M10 16c-1.1 0-2-.9-2-2v-4c0-1.1.9-2 2-2h4c1.1 0 2 .9 2 2'), knock(fill(rect(14, 14, 8, 8, 2)))],
    },
    'sticky-note-plus': {
      lucide: 'sticky-note-plus', note: 'The note is filled whole with its fold as a cut, and the plus knocked out of its corner.',
      steps: [fill('M15 3H5a2 2 0 0 0-2 2v14a2 2 0 0 0 2 2h14a2 2 0 0 0 2-2V9a2.4 2.4 0 0 0-.706-1.706l-3.588-3.588A2.4 2.4 0 0 0 15 3Z'), cut('M15 3v5a1 1 0 0 0 1 1h5'), knock(stroke('M18 15v6m3-3h-6'))],
    },
    // On the body of volume-2's twin above, so that it does not move when the level changes.
    'volume-zero': { lucide: 'volume', note: 'The speaker alone, filled: nothing is heard at this level (T2762). The concept "volume" above is volume-2\'s twin.', steps: [fill(SPEAKER)] },
    'volume-1': { lucide: 'volume-1', note: 'The speaker is filled; the wave stays a stroke.', steps: [fill(SPEAKER), stroke('M16 9a5 5 0 0 1 0 6')] },
    'volume-x': { lucide: 'volume-x', note: 'The speaker is filled; the cross stays strokes.', steps: [fill(SPEAKER), stroke('M16.5 14.5l5-5M16.5 9.5l5 5')] },
  };
}

// Twins of our own outlines (kit/design/icons/overrides/<name>.svg), built by the same rules into
// overrides/<name>.filled.svg. They are constructed from our drawing, not from Lucide's, so the
// icon set's manifest names them as overrides. The share twin above stays as the twin of Lucide's
// share, for the comparison page; the icon set ships this one.
export const own = {
  folder: {
    note: 'After the reference app\'s taller folder (T179): Lucide\'s folder with its body one unit taller, the bottom line at 21 instead of 20, the tab unchanged; filled whole, as the twin of Lucide\'s folder.',
    steps: [fill('M20 21a2 2 0 0 0 2-2V8a2 2 0 0 0-2-2h-7.9a2 2 0 0 1-1.69-.9L9.6 3.9A2 2 0 0 0 7.93 3H4a2 2 0 0 0-2 2v14a2 2 0 0 0 2 2Z')],
  },
  'folder-plus': {
    note: 'The new folder, on the taller folder (T179): the reference app\'s taller folder is itself a folder with a plus. The body is the folder\'s, its bottom line at 21; the plus is Lucide\'s, moved down half a unit to stay centered in the taller body (13.5, between the body\'s top at 6 and its bottom at 21); filled whole with the plus cut out, as the twin of Lucide\'s folder-plus.',
    steps: [fill('M20 21a2 2 0 0 0 2-2V8a2 2 0 0 0-2-2h-7.9a2 2 0 0 1-1.69-.9L9.6 3.9A2 2 0 0 0 7.93 3H4a2 2 0 0 0-2 2v14a2 2 0 0 0 2 2Z'), cut('M12 10.5v6M9 13.5h6')],
  },
  share: {
    note: 'Our share (T132, redrawn in T139 and T179): a box open at the top with an arrow rising out of it. The box is held to the folder\'s lines (its bottom on the taller folder\'s bottom, 21; its top at 8, 2 below the folder body\'s top) and is 14 wide (5 to 19), so that it is close to square, 14 by 13 on its centre lines; the arrow may pass the folder\'s top (its tip at 2). The box is filled and the shaft stands in a slot 6 units wide, as in the twin of Lucide\'s share, so the gap each side of the shaft is 2 units; the slot\'s round bottom keeps the same 2 units below the shaft\'s end (13), and leaves 6 units of fill under it.',
    steps: [fill(rect(5, 8, 14, 13, 2)), hole('M9 6V13A3 3 0 0 0 15 13V6Z'), stroke('M12 2v11'), stroke('M9 5l3-3l3 3')],
  },
};

// "Lucide, adjusted": a few optical corrections to the outlines, applied to the twins as well.
// Each entry replaces the outline's body (Lucide's stroke attributes are added by build.mjs);
// `twinShift` moves the filled twin by the same amount.
export const adjusted = {
  plus: { d: 'M4 12h16m-8-8v16', why: 'Longer arms: the plus spans 75% of the box instead of 66%.' },
  close: { d: 'M18.5 5.5l-13 13m0-13l13 13', why: 'Longer arms: the cross spans 67% of the box instead of 59%.' },
  chat: { shift: [0, -0.75], why: 'Moved up 0.75 (0.5 px at 16 px): its tail made it sit low.' },
};
