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
const FOLD = 'M14 2v5a1 1 0 0 0 1 1h5';

// note: a sentence for the page where the twin needed a judgement call.
export const twins = {
  folder: { lucide: 'folder', steps: [fill('M20 20a2 2 0 0 0 2-2V8a2 2 0 0 0-2-2h-7.9a2 2 0 0 1-1.69-.9L9.6 3.9A2 2 0 0 0 7.93 3H4a2 2 0 0 0-2 2v13a2 2 0 0 0 2 2Z')] },
  'folder-open': {
    lucide: 'folder-open',
    note: 'The back and the front flap are filled as two parts, split by a gap along the flap\'s edge.',
    steps: [
      fill('M4 20a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2h3.9a2 2 0 0 1 1.69.9l.81 1.2a2 2 0 0 0 1.67.9H18a2 2 0 0 1 2 2v2H9.24a2 2 0 0 0-1.74 1.1L4 20Z'),
      knock(fill('M9.24 10H20a2 2 0 0 1 1.94 2.5l-1.54 6a2 2 0 0 1-1.95 1.5H4l3.5-8.9A2 2 0 0 1 9.24 10Z')),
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
    lucide: 'copy', note: 'The front sheet is filled; the sheet behind stays a stroke.',
    steps: [stroke('M4 16c-1.1 0-2-.9-2-2V4c0-1.1.9-2 2-2h10c1.1 0 2 .9 2 2'), fill(rect(8, 8, 14, 14, 2))],
  },
  share: {
    lucide: 'share', note: 'The tray is filled and the arrow knocked out of it.',
    steps: [fill('M4 12v8a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2v-8Z'), knock(stroke('M12 2v13')), stroke('m16 6l-4-4l-4 4')],
  },
  star: { lucide: 'star', steps: [fill('M11.525 2.295a.53.53 0 0 1 .95 0l2.31 4.679a2.12 2.12 0 0 0 1.595 1.16l5.166.756a.53.53 0 0 1 .294.904l-3.736 3.638a2.12 2.12 0 0 0-.611 1.878l.882 5.14a.53.53 0 0 1-.771.56l-4.618-2.428a2.12 2.12 0 0 0-1.973 0L6.396 21.01a.53.53 0 0 1-.77-.56l.881-5.139a2.12 2.12 0 0 0-.611-1.879L2.16 9.795a.53.53 0 0 1 .294-.906l5.165-.755a2.12 2.12 0 0 0 1.597-1.16z')] },
  heart: { lucide: 'heart', steps: [fill('M2 9.5a5.5 5.5 0 0 1 9.591-3.676a.56.56 0 0 0 .818 0A5.49 5.49 0 0 1 22 9.5c0 2.29-1.5 4-3 5.5l-5.492 5.313a2 2 0 0 1-3 .019L5 15c-1.5-1.5-3-3.2-3-5.5')] },
  bell: {
    lucide: 'bell', note: 'The clapper becomes a solid half disc.',
    steps: [fill('M3.262 15.326A1 1 0 0 0 4 17h16a1 1 0 0 0 .74-1.673C19.41 13.956 18 12.499 18 8A6 6 0 0 0 6 8c0 4.499-1.411 5.956-2.738 7.326Z'), fill('M10.268 21a2 2 0 0 0 3.464 0Z')],
  },
  user: { lucide: 'user', steps: [fill(circle(12, 7, 4)), fill('M19 21v-2a4 4 0 0 0-4-4H9a4 4 0 0 0-4 4v2Z')] },
  users: {
    lucide: 'users', note: 'The person behind is filled too, as the visible crescents of head and shoulder.',
    steps: [
      fill(circle(9, 7, 4)), fill('M16 21v-2a4 4 0 0 0-4-4H6a4 4 0 0 0-4 4v2Z'),
      fill('M16 3.128a4 4 0 0 1 0 7.744Z'), fill('M22 21v-2a4 4 0 0 0-3-3.87V21Z'),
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
    lucide: 'calendar', note: 'The header line becomes a gap; the rings merge into the filled header and show only as bumps above it (knocking them out left the header too thin).',
    steps: [fill(rect(3, 3, 18, 18, 2)), cut('M3 9h18'), stroke('M8 2v3m8-3v3')],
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
    lucide: 'panel-left', note: 'Only the sidebar panel is filled; the rest of the window stays an outline.',
    steps: [stroke(rect(3, 3, 18, 18, 2)), fill('M9 3H5a2 2 0 0 0-2 2v14a2 2 0 0 0 2 2h4Z')],
  },
  window: {
    lucide: 'app-window', note: 'Filled whole, with the title bar\'s line and its two dividers as cuts (filling only the bar made it the lightest twin).',
    steps: [fill(rect(2, 4, 20, 16, 2)), cut('M2 8h20'), cut('M14 4v4m4-4v4', 1.5)],
  },
  terminal: { lucide: 'square-terminal', steps: [fill(rect(3, 3, 18, 18, 2)), cut('m7 11l2-2l-2-2m4 6h4')] },
  battery: {
    lucide: 'battery-full', note: 'The charge bars are dropped: a full battery is a solid body.',
    steps: [fill(rect(2, 6, 16, 12, 2)), stroke('M22 14v-4')],
  },
  volume: {
    lucide: 'volume-2', note: 'The speaker is filled; the waves stay strokes.',
    steps: [fill('M11 4.702a.705.705 0 0 0-1.203-.498L6.413 7.587A1.4 1.4 0 0 1 5.416 8H3a1 1 0 0 0-1 1v6a1 1 0 0 0 1 1h2.416a1.4 1.4 0 0 1 .997.413l3.383 3.384A.705.705 0 0 0 11 19.298z'), stroke('M16 9a5 5 0 0 1 0 6m3.364 3.364a9 9 0 0 0 0-12.728')],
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
};

// "Lucide, adjusted": a few optical corrections to the outlines, applied to the twins as well.
// Each entry replaces the outline's body (Lucide's stroke attributes are added by build.mjs);
// `twinShift` moves the filled twin by the same amount.
export const adjusted = {
  plus: { d: 'M4 12h16m-8-8v16', why: 'Longer arms: the plus spans 75% of the box instead of 66%.' },
  close: { d: 'M18.5 5.5l-13 13m0-13l13 13', why: 'Longer arms: the cross spans 67% of the box instead of 59%.' },
  chat: { shift: [0, -0.75], why: 'Moved up 0.75 (0.5 px at 16 px): its tail made it sit low.' },
};
