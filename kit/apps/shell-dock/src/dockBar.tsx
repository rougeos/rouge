// The bar and what is in it (T780): the launcher's button, a line, the apps. Each item is placed by
// dockGeometry.ts, and the bar and the items make room together, on the standard motion's Resize.
import { useRef, type FC } from "react";
import { Icon } from "@rouge-kit/components";
import { layoutGrid } from "@rouge-kit/icons";
import { t } from "@rouge-kit/intl";
import { useViewSize, type HostNode } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { DockAppItem } from "./dockAppItem.tsx";
import { EDGE, layoutDock, metricsFor, SEPARATOR, type DockSize } from "./dockGeometry.ts";
import { DockItem } from "./dockItem.tsx";
import { useDockApps } from "./useDockApps.ts";

//
// Constants.
//

const LAUNCHER = "launcher";

//
// Props.
//

interface DockBarProps {
  readonly size: DockSize;
  readonly testID: string;
}

//
// Style.
//

const Room = tiwi.view`
  flex
  flex-col
  size-full
  items-center
  justify-end
`;

const Bar = tiwi.view`
  relative
  shrink-0
  corner-continuous
  bg-chrome
  translucent:bg-material
  border-hairline
  border-line-1
  dark:border-line-2
  shadow-menu
  motion-resize
`;

const LauncherTile = tiwi.view`
  flex
  size-full
  items-center
  justify-center
  corner-continuous
  text-primary
  bg-fill-3
`;

const Separator = tiwi.view`
  absolute
  w-px
  bg-line-2
`;

//
// Component.
//

export const DockBar: FC<DockBarProps> = props => {
  const { size, testID } = props;
  const { apps, onLauncher, onPress, onAsk, onKeep, onForceQuit } = useDockApps();
  const room = useRef<HostNode>(null);
  const width = useViewSize(room)?.width;

  const keys = [LAUNCHER, SEPARATOR, ...(apps ?? []).map(({ id }) => id)];
  const metrics = metricsFor(size, keys, width ?? 0);
  const { tile, inset, radius } = metrics;
  const layout = layoutDock(keys, metrics);

  return (
    <Room ref={room} role="none" style={{ pb: EDGE }}>
      {apps && width !== undefined ? (
        <Bar isWindowMaterial takesPointer role="toolbar" aria-label={t`Dock`} testID={testID} style={{ w: layout.width, h: layout.height, radius }}>
          <DockItem start={layout.starts.get(LAUNCHER)!} metrics={metrics} label={t`Apps`} testID={`${testID}-${LAUNCHER}`} onPress={onLauncher}>
            <LauncherTile role="none" style={{ radius: radius - inset }}><Icon icon={layoutGrid} size={Math.round(tile * 0.54)} stroke={1.75} /></LauncherTile>
          </DockItem>
          <Separator role="none" style={{ abs: [layout.starts.get(SEPARATOR)!, inset + tile * 0.14], h: tile * 0.72 }} />
          {apps.map(app => (
            <DockAppItem
              key={app.id}
              app={app}
              start={layout.starts.get(app.id)!}
              metrics={metrics}
              testID={`${testID}-${app.id}`}
              onPress={() => onPress(app)}
              onAsk={() => onAsk(app)}
              onKeep={isKept => onKeep(app, isKept)}
              onForceQuit={() => onForceQuit(app)}
            />
          ))}
        </Bar>
      ) : null}
    </Room>
  );
};
