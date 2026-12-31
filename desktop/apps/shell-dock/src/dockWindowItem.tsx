// A minimized window at the dock's end (T2390): its small picture (T2393), or its app's icon where there is
// none, with the window's title as its name. A press brings the window back as it was.
import { useState, type FC } from "react";
import { AppIcon } from "@rouge-kit/components";
import { t } from "@rouge-kit/intl";
import { tiwi } from "@rouge-kit/style";
import { DRAWN, type DockMetrics } from "./dockGeometry.ts";
import { DockItem } from "./dockItem.tsx";
import { windowLabel, windowMenu } from "./dockMenus.ts";
import type { DockWindow } from "./dockRow.ts";
import { WindowPicture } from "./windowPicture.tsx";

//
// Props.
//

interface DockWindowItemProps {
  readonly window: DockWindow;
  readonly start: number;
  readonly metrics: DockMetrics;
  readonly testID: string;
  readonly onBring: (window: number) => void;
}

//
// Style.
//

const AppPicture = tiwi.view`
  absolute
`;

//
// Component.
//

export const DockWindowItem: FC<DockWindowItemProps> = props => {
  const { window: { window, name, icon, picture, isComing }, start, metrics, testID, onBring } = props;
  const [isHeld, setIsHeld] = useState(false);
  const side = metrics.tile * DRAWN;
  const margin = (metrics.tile - side) / 2;
  const bring = () => onBring(window);

  return (
    <DockItem start={start} metrics={metrics} label={windowLabel(name)} description={t`Minimized window`} menu={windowMenu()} testID={testID} onPress={bring} onHold={setIsHeld} onMenu={bring}>
      {picture ? (
        <WindowPicture window={window} size={picture} icon={icon} tile={metrics.tile} isHeld={isHeld} isComing={isComing} testID={`${testID}-picture`} />
      ) : (
        <AppPicture role="none" style={{ abs: [margin, margin], w: side, h: side }}><AppIcon icon={icon} size={side} /></AppPicture>
      )}
    </DockItem>
  );
};
