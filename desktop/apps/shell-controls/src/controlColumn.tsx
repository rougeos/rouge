// What the column holds (design/notifications.md, section 15): the tiles, two a row, then the
// bars, then the notices, in one scroll the column's whole height. A tile or a bar without its
// service is not there.
//
// The keyboard: the focus goes to the first tile as the column opens; the tiles are one stop of Tab
// and the arrows move among them; Escape gives the column back.
//
// Where the arrows along the bar brought it (T1790), the focus is on the column itself: Left and Right go
// on along the bar, until Down or Tab goes in to the first tile. From then on the arrows are the column's.
import { useCallback, useEffect, useRef, type FC } from "react";
import { native, type HostNode, type KeyDownEvent } from "@rouge-kit/react";
import { Column, Row } from "@rouge-kit/components";
import { t } from "@rouge-kit/intl";
import { NoticeList } from "@rouge-kit/shell-notices";
import { tiwi } from "@rouge-kit/style";
import { AccessibilityTile } from "./accessibilityTile.tsx";
import { BatteryTile } from "./batteryTile.tsx";
import { BluetoothTile } from "./bluetoothTile.tsx";
import { BrightnessBar } from "./brightnessBar.tsx";
import { DarkModeTile } from "./darkModeTile.tsx";
import { DoNotDisturbTile } from "./doNotDisturbTile.tsx";
import { KeepAwakeTile } from "./keepAwakeTile.tsx";
import { SoundTile } from "./soundTile.tsx";
import type { BarRow } from "./useDesktopEdge.ts";
import { VolumeBar } from "./volumeBar.tsx";
import { WifiTile } from "./wifiTile.tsx";

//
// Constants.
//

const KEYS = ["Escape"];
const KEYS_OUTSIDE = [...KEYS, "ArrowLeft", "ArrowRight", "ArrowDown"];

//
// Props.
//

interface ControlColumnProps {
  /** The focus goes to the first tile as the column appears, or to the column itself with a `row`. */
  readonly isTakingFocus: boolean;
  /** The arrows are the bar's still, and the focus is on the column itself. */
  readonly row?: BarRow;
  readonly testID: string;
  readonly onClose: () => void;
  /** Escape, and with a `row` the arrows along the bar. */
  readonly onKey?: (e: KeyDownEvent) => void;
  /** The focus went from the column itself to what is in it. */
  readonly onGoIn?: () => void;
}

//
// Style.
//

const Scroller = tiwi.scroll`
  h-full
  scroll-fade
  bounce-always-y
`;

const Layout = tiwi(Column)`
  gap-2
  px-4
  pt-3
  pb-4
  text-primary
`;

const Tiles = tiwi(Row)`
  flex-wrap
  gap-2
`;

const Bars = tiwi(Column)`
  gap-2
  pt-1
`;

//
// Component.
//

export const ControlColumn: FC<ControlColumnProps> = props => {
  const { isTakingFocus, row, testID, onClose, onKey, onGoIn } = props;
  const own = useRef<HostNode>(null);
  // The first tile there is: they attach in the order they are drawn.
  const first = useRef<HostNode | null>(null);
  const takeFirst = useCallback((node: HostNode | null) => {
    first.current ??= node;
  }, []);
  useEffect(() => {
    const to = row ? own.current : first.current;
    if (isTakingFocus && to) {
      native.focus(to);
    }
  }, []);
  const onKeyDown = (e: KeyDownEvent) => {
    if (e.key === "ArrowDown" && first.current) {
      native.focus(first.current);
    } else {
      onKey?.(e);
    }
  };

  const place = row?.place;

  return (
    <Scroller>
      <Layout
        ref={own}
        role="dialog"
        // The place among the bar's menus is part of the name: of a dialog a reader says the description twice.
        aria-label={place === undefined ? t`Controls and Notifications` : t`Controls and Notifications, ${place}`}
        focusable={row !== undefined}
        keys={row ? KEYS_OUTSIDE : KEYS}
        testID={testID}
        onKeyDown={onKeyDown}
        onBlur={onGoIn}
      >
        {/* No named group: a reader says a named group's own texts again, the battery's after the dialog had. */}
        <Tiles role="none" focusGroup testID={`${testID}-tiles`}>
          <WifiTile toggleRef={takeFirst} testID={`${testID}-wifi`} />
          <BluetoothTile toggleRef={takeFirst} testID={`${testID}-bluetooth`} />
          <DoNotDisturbTile toggleRef={takeFirst} testID={`${testID}-do-not-disturb`} />
          <AccessibilityTile toggleRef={takeFirst} testID={`${testID}-accessibility`} />
          <BatteryTile testID={`${testID}-battery`} />
          <DarkModeTile toggleRef={takeFirst} testID={`${testID}-dark`} />
          <KeepAwakeTile toggleRef={takeFirst} testID={`${testID}-keep-awake`} />
          <SoundTile toggleRef={takeFirst} testID={`${testID}-sound`} />
        </Tiles>
        <Bars role="none">
          <BrightnessBar testID={`${testID}-brightness`} />
          <VolumeBar testID={`${testID}-volume`} />
        </Bars>
        <NoticeList testID={`${testID}-notices`} onOpened={onClose} onEmptied={() => first.current && native.focus(first.current)} />
      </Layout>
    </Scroller>
  );
};
