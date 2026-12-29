// The dock under the overview's prototype (T801), as T780 settled its look. Pressing an app here opens
// one more window of it, to see what that does to the others.
import type { FC } from "react";
import { tiwi } from "@rouge-kit/style";
import { t } from "@rouge-kit/intl";
import { Pressable } from "@rouge-kit/components";
import { APPS, KEPT, type AppId } from "../dock/dock-apps.ts";
import { METRICS, SCREEN_H, SCREEN_W } from "../dock/dock-geometry.ts";
import { DockPicture } from "../dock/dockPicture.tsx";

//
// Constants.
//

const M = METRICS.regular;
const WIDTH = KEPT.length * (M.tile + M.gap) - M.gap + 2 * M.inset, HEIGHT = M.tile + 2 * M.inset;

//
// Props.
//

interface OverviewDockProps {
  readonly material: Record<string, unknown>;
  readonly onOpenWindow: (app: AppId) => void;
}

//
// Style.
//

const Bar = tiwi.view`
  absolute
  corner-continuous
  border-hairline
  border-line-1
  dark:border-line-2
  shadow-menu
`;

const Tile = tiwi(Pressable)`
  relative
`;

const Place = tiwi.view`
  absolute
`;

//
// Component.
//

export const OverviewDock: FC<OverviewDockProps> = props => {
  const { material, onOpenWindow } = props;
  return (
    <Bar role="group" aria-label={t`Dock`} style={{ abs: [(SCREEN_W - WIDTH) / 2, SCREEN_H - M.edge - HEIGHT], w: WIDTH, h: HEIGHT, radius: M.radius, ...material }}>
      {KEPT.map((app, i) => (
        <Place key={app} role="none" style={{ abs: [M.inset + i * (M.tile + M.gap), M.inset] }}>
          <Tile label={t`New ${APPS[app].name} Window`} testID={`overview-dock-${app}`} style={{ w: M.tile, h: M.tile }} onPress={() => onOpenWindow(app)}>
            <DockPicture of={APPS[app].icon} tile={M.tile} />
          </Tile>
        </Place>
      ))}
    </Bar>
  );
};
