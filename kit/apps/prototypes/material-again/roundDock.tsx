// The dock of T2753 (from T1604), on the material: the measures of the dock's own round (T780, its second look),
// with the apps' own icons. It takes no press here.
import { existsSync } from "node:fs";
import { dirname, join } from "node:path";
import type { FC } from "react";
import { Image } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import type { Paint } from "./choices.ts";

//
// Constants.
//

const APPS = [
  { id: "Files", isRunning: true }, { id: "Browser" }, { id: "Mail", isRunning: true }, { id: "Messages" }, { id: "Calendar" }, { id: "Notes", isRunning: true },
  { id: "Photos" }, { id: "Music" }, { id: "Terminal" }, { id: "Settings" },
];

/** A tile, the room between two and on every side of them, and the corner around it. */
const SIZES = { small: { tile: 40, gap: 10, radius: 19 }, regular: { tile: 48, gap: 12, radius: 23 } };

/** An icon's file is 1024 wide, its tile 832 of them (design/app-icons.md). */
const FILE_SHARE = 1024 / 832;

// The bundle is built elsewhere: the icons are found from the folder the canvas was started in.
const ICONS = (() => {
  for (let at = process.cwd(); ; at = dirname(at)) {
    const found = [at, join(at, "kit")].map(p => join(p, "design", "app-icons")).find(existsSync);
    if (found || at === dirname(at)) {
      return found ?? "";
    }
  }
})();

//
// Props.
//

interface RoundDockProps {
  readonly size: keyof typeof SIZES;
  readonly material: Paint;
}

//
// Style.
//

const Bar = tiwi.view`
  relative
  corner-continuous
  border-hairline
  border-line-1
  dark:border-line-2
  shadow-menu
`;

const Mark = tiwi.view`
  size-1
  rounded-full
  bg-inverse
`;

//
// Functions.
//

export function dockSize(size: keyof typeof SIZES): readonly [number, number] {
  const { tile, gap } = SIZES[size];
  return [APPS.length * (tile + gap) + gap, tile + 2 * gap];
}

//
// Component.
//

export const RoundDock: FC<RoundDockProps> = props => {
  const { size, material } = props;
  const { tile, gap, radius } = SIZES[size];
  const [width, height] = dockSize(size);
  const side = tile * FILE_SHARE, margin = (tile - side) / 2;

  return (
    <Bar role="none" style={{ w: width, h: height, radius, ...material }}>
      {APPS.map((app, i) => {
        const x = gap + i * (tile + gap);
        return (
          <view key={app.id} role="none">
            <Image source={{ path: join(ICONS, `com.rougeos.${app.id}.svg`) }} isDecorative style={{ abs: [x + margin, gap + margin], w: side, h: side }} />
            {app.isRunning ? <Mark role="none" style={{ abs: [x + tile / 2 - 2, gap + tile + gap / 2 - 2] }} /> : undefined}
          </view>
        );
      })}
    </Bar>
  );
};
