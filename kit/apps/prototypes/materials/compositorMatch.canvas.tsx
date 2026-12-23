// The material drawn in a window, for the comparison with the compositor's (T530): flat blocks of
// six colors, 80 points a side, under a panel of the material (`bg-material` over
// `backdrop-material`) where the compositor's check puts a window whose whole surface is the
// material. The compositor's probe draws the same blocks (desktop/compositor/examples/
// probe-client.rs, `blocks`), and desktop/compositor/test/material-look.py --match compares the
// two pictures over the panel inset by 30 points: its mean and worst channel difference.
import { entry } from "@rouge-kit/canvas";
import { tiwi } from "@rouge-kit/style";

//
// Constants.
//

const W = 1280, H = 800, CELL = 80;
// As probe-client.rs has them, in the same order.
const BLOCKS = ["#d94a3a", "#e8a33d", "#4fa35a", "#3a7bd5", "#8a4fd0", "#2b2f3a"] as const;
const CELLS = Array.from({ length: (W / CELL) * (H / CELL) }, (_, i) => i);
// The compositor's check's window (material-look.py, MATCH).
const PANEL = { x: 380, y: 240, w: 560, h: 380 } as const;

//
// Style.
//

const Stage = tiwi.view`
  relative
`;

const Panel = tiwi.view`
  bg-material
  backdrop-material
  rounded-window
  corner-continuous
`;

//
// Component.
//

export const CompositorMatch = entry("Material: the compositor's match", () => (
  <Stage style={{ w: W, h: H }}>
    {CELLS.map(i => {
      const cx = i % (W / CELL), cy = Math.floor(i / (W / CELL));
      return <view key={i} style={{ abs: [cx * CELL, cy * CELL], w: CELL, h: CELL, fill: BLOCKS[(cx + 2 * cy) % BLOCKS.length] }} />;
    })}
    <Panel testID="match-panel" style={{ abs: [PANEL.x, PANEL.y], w: PANEL.w, h: PANEL.h }} />
  </Stage>
), { group: "Lab/Materials", size: [W, H] });
