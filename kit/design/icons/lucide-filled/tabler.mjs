// Filled twins we draw for Tabler icons that have none (same construction steps as twins.mjs,
// from Tabler's own outline geometry: 24 grid, 2 px stroke, round caps and joins).
import { shapes } from './twins.mjs';

const { circle, rect } = shapes;
const fill = (d) => ({ op: 'fill', d });
const stroke = (d, w) => ({ op: 'stroke', d, w });
const knock = (step, g) => ({ op: 'knock', step, g });

export const tablerTwins = {
  share: {
    tabler: 'share-2', note: 'The tray is closed and filled; the arrow is knocked out of it.',
    steps: [fill(rect(5, 9, 14, 12, 2)), knock(stroke('M12 14V3')), stroke('M9 6l3-3l3 3')],
  },
  users: {
    tabler: 'users',
    steps: [fill(circle(9, 7, 4)), fill('M3 21v-2a4 4 0 0 1 4-4h4a4 4 0 0 1 4 4v2Z'), fill('M16 3.13a4 4 0 0 1 0 7.75Z'), fill('M21 21v-2a4 4 0 0 0-3-3.85V21Z')],
  },
  volume: {
    tabler: 'volume', note: 'The speaker is filled; the waves stay strokes.',
    steps: [fill('M6 15H4a1 1 0 0 1-1-1v-4a1 1 0 0 1 1-1h2l3.5-4.5A.8.8 0 0 1 11 5v14a.8.8 0 0 1-1.5.5z'), stroke('M15 8a5 5 0 0 1 0 8m2.7-11a9 9 0 0 1 0 14')],
  },
};
