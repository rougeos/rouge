// An app in the dock (T780, T662): its icon, how it is, and its menu.
//
// The name over an icon is always the app's name (the owner, 2026-12-26: "Keep it as the app name.").
// How the app is, is on the icon, in the first line of its menu, and said after its name by assistive
// technology:
//
// - the dot under it: it runs, with windows or without. It is there as the app opens, and pulses if
//   that takes a moment;
// - the icon darkened, with a spinner: it is not open after 10 s, or it does not answer, as its window
//   is then (D202);
// - the red mark at its corner: it quit by a fault, or could not open. A press opens it again, and
//   Dismiss in its menu takes the mark away.
import { useEffect, useState, type FC } from "react";
import { AppIcon, Row } from "@rouge-kit/components";
import { tiwi } from "@rouge-kit/style";
import { DRAWN, type DockMetrics } from "./dockGeometry.ts";
import { DockItem } from "./dockItem.tsx";
import { appMenu, appStateText, WINDOW_VALUE } from "./dockMenus.ts";
import { hasEnded, type DockApp } from "./dockRow.ts";

//
// Constants.
//

/** An app that opens within this is not said to be opening: nothing flashes for it. */
const SAID_AFTER_MS = 300;

//
// Props.
//

interface DockAppItemProps {
  readonly app: DockApp;
  readonly start: number;
  readonly metrics: DockMetrics;
  readonly testID: string;
  readonly onPress: () => void;
  readonly onAsk: () => void;
  /** One of its windows, by its number. */
  readonly onBring: (window: number) => void;
  readonly onMove: () => void;
  readonly onKeep: (isKept: boolean) => void;
  readonly onDismiss: () => void;
  readonly onQuit: () => void;
  readonly onForceQuit: () => void;
}

//
// Style.
//

const Picture = tiwi.view`
  absolute
`;

const DotPlace = tiwi(Row)`
  size-full
  items-center
  justify-center
`;

const Dot = tiwi.view`
  size-1
  rounded-full
  bg-inverse

  ${{
    pulsing: "loop-pulse",
  }}
`;

const Fault = tiwi(Row)`
  h-4
  min-w-4
  items-center
  justify-center
  rounded-full
  bg-danger
`;

const FaultText = tiwi.text`
  text-[11px]
  leading-[14px]
  font-semibold
  text-on-accent
`;

//
// Component.
//

export const DockAppItem: FC<DockAppItemProps> = props => {
  const { app, start, metrics, testID, onPress, onAsk, onBring, onMove, onKeep, onDismiss, onQuit, onForceQuit } = props;
  const { condition } = app;
  const isStarting = condition === "starting";
  const [isSaid, setIsSaid] = useState(false);

  useEffect(() => {
    if (!isStarting) {
      return;
    }
    const timer = setTimeout(() => setIsSaid(true), SAID_AFTER_MS);
    return () => {
      clearTimeout(timer);
      setIsSaid(false);
    };
  }, [isStarting]);

  const shown = isStarting && !isSaid ? "running" : condition;
  const side = metrics.tile * DRAWN;
  const margin = (metrics.tile - side) / 2;

  const pick = (value: string) => {
    if (value.startsWith(WINDOW_VALUE)) {
      onBring(Number(value.slice(WINDOW_VALUE.length)));
    } else if (value === "move") {
      onMove();
    } else if (value === "open") {
      onPress();
    } else if (value === "keep") {
      onKeep(!app.isKept);
    } else if (value === "dismiss") {
      onDismiss();
    } else if (value === "quit") {
      onQuit();
    } else if (value === "quitByForce") {
      onForceQuit();
    }
  };

  return (
    <DockItem
      start={start}
      metrics={metrics}
      label={app.name}
      description={appStateText(app.name, shown)}
      menu={appMenu(app, shown)}
      testID={testID}
      mark={condition === "closed" || hasEnded(condition) ? undefined : <DotPlace role="none"><Dot role="none" $pulsing={shown === "starting"} /></DotPlace>}
      badge={hasEnded(condition) ? <Fault role="none"><FaultText role="none">!</FaultText></Fault> : undefined}
      onPress={onPress}
      onMenu={pick}
      onMenuOpen={onAsk}
    >
      <Picture role="none" style={{ abs: [margin, margin], w: side, h: side }}>
        <AppIcon icon={app.icon} size={side} isNotResponding={condition === "late" || condition === "stuck"} />
      </Picture>
    </DockItem>
  );
};
