// The bar and what is in it (T780): the launcher's button, a line, the apps, and after another
// line the minimized windows. Each item is placed by dockGeometry.ts, and the bar and the items make room together, on the standard motion's Resize.
import { useRef, type FC } from "react";
import { Icon, Row } from "@rouge-kit/components";
import { layoutGrid } from "@rouge-kit/icons";
import { t } from "@rouge-kit/intl";
import { useViewSize, type HostNode } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { DockAppItem } from "./dockAppItem.tsx";
import { EDGE, layoutDock, metricsFor, SEPARATOR, surfaceHeight, WINDOWS_SEPARATOR, type DockSize } from "./dockGeometry.ts";
import { DockItem } from "./dockItem.tsx";
import { DockWindowItem } from "./dockWindowItem.tsx";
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
  relative
  size-full
`;

const Bar = tiwi.view`
  absolute
  corner-continuous
  bg-chrome
  translucent:bg-material
  shadow-menu
  motion-resize
`;

// Apart from the bar: as its border it would move all that is in it by its own width.
const Edge = tiwi.view`
  absolute
  inset-0
  corner-continuous
  border-hairline
  border-line-1
  dark:border-line-2
`;

const LauncherTile = tiwi(Row)`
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
  const { apps, minimized, onLauncher, onPress, onAsk, onBring, onKeep, onDismiss, onForceQuit } = useDockApps();
  const room = useRef<HostNode>(null);
  const width = useViewSize(room)?.width;

  const windows = minimized.map(({ window }) => `window-${window}`);
  const keys = [LAUNCHER, SEPARATOR, ...(apps ?? []).map(({ id }) => id), ...(windows.length > 0 ? [WINDOWS_SEPARATOR, ...windows] : [])];
  const metrics = metricsFor(size, keys, width ?? 0);
  const { tile, inset, radius } = metrics;
  const layout = layoutDock(keys, metrics);
  // On whole points: its width is odd, for the line in it, and on a half one the icons would be soft.
  const start = Math.floor(((width ?? 0) - layout.width) / 2);
  const top = surfaceHeight(size) - EDGE - layout.height;

  return (
    <Room ref={room} role="none">
      {apps && width !== undefined ? (
        <Bar isWindowMaterial takesPointer role="toolbar" aria-label={t`Dock`} testID={testID} style={{ abs: [start, top], w: layout.width, h: layout.height, radius }}>
          <Edge role="none" style={{ radius }} />
          <DockItem start={layout.starts.get(LAUNCHER)!} metrics={metrics} label={t`Apps`} testID={`${testID}-${LAUNCHER}`} onPress={onLauncher}>
            <LauncherTile role="none" style={{ radius: radius - inset }}><Icon icon={layoutGrid} size={Math.round(tile * 0.54)} stroke={1.75} /></LauncherTile>
          </DockItem>
          {[SEPARATOR, WINDOWS_SEPARATOR].flatMap(key => {
            const at = layout.starts.get(key);
            return at === undefined ? [] : [<Separator key={key} role="none" style={{ abs: [at, inset + tile * 0.14], h: tile * 0.72 }} />];
          })}
          {apps.map(app => (
            <DockAppItem
              key={app.id}
              app={app}
              start={layout.starts.get(app.id)!}
              metrics={metrics}
              testID={`${testID}-${app.id}`}
              onPress={() => onPress(app)}
              onAsk={() => onAsk(app)}
              onBring={onBring}
              onKeep={isKept => onKeep(app, isKept)}
              onDismiss={() => onDismiss(app)}
              onForceQuit={() => onForceQuit(app)}
            />
          ))}
          {minimized.map((window, i) => (
            <DockWindowItem key={windows[i]} window={window} start={layout.starts.get(windows[i]!)!} metrics={metrics} testID={`${testID}-${windows[i]}`} onBring={onBring} />
          ))}
        </Bar>
      ) : null}
    </Room>
  );
};
