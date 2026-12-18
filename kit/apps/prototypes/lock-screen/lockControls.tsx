// The controls at the lock screen's edges (T205), on the popup material so that the library's
// buttons read in both appearances over any background: at the bottom end, accessibility, the
// keyboard layout and power, each a menu (power: Sleep, Restart, Shut Down, there in every state of
// the screen, so nobody is ever stuck); at the top end, the network and the battery, which say
// their state and open nothing. Accessibility has no glyph of its own in our icon set; the open
// hand stands in for it (named in kit/design/lock-screen.md).
import { useState, type FC } from "react";
import { tiwi } from "@rouge-kit/style";
import { batteryMedium, hand, power, wifi } from "@rouge-kit/icons";
import { Button, Icon, IconButton, Menu, Row, Text } from "@rouge-kit/components";
import { strings } from "./strings.ts";

//
// Props.
//

interface LockControlsProps {
  /** Distance from the screen's edges (more on a screen with rounded corners). */
  readonly inset: number;
}

//
// Style.
//

const Pill = tiwi(Row)`
  absolute
  items-center
  gap-1
  p-1
  rounded-full
  corner-continuous
  bg-frosted-2
  backdrop-blur-popup
  border-hairline
  border-line-1
`;

const Status = tiwi(Row)`
  items-center
  gap-1.5
  px-2
  h-6
  text-primary
`;

//
// Component.
//

export const LockControls: FC<LockControlsProps> = props => {
  const { inset } = props;
  const [layout, setLayout] = useState<string>(strings.layouts[0]);
  const [aids, setAids] = useState<readonly string[]>([]);
  const toggle = (v: string) => setAids(a => (a.includes(v) ? a.filter(x => x !== v) : [...a, v]));

  return (
    <>
      <Pill role="group" aria-label={strings.status} testID="lock-status" style={{ abs: [null, inset, inset, null] }}>
        <Status role="image" aria-label={strings.network}><Icon icon={wifi} size={16} stroke={1.75} /></Status>
        <Status role="image" aria-label={strings.battery}>
          <Icon icon={batteryMedium} size={16} stroke={1.75} />
          <Text role="none">82%</Text>
        </Status>
      </Pill>
      <Pill role="toolbar" aria-label={strings.controls} testID="lock-controls" style={{ abs: [null, null, inset, inset] }}>
        <Menu
          label={strings.accessibility}
          align="end"
          entries={[strings.screenReader, strings.largerText, strings.highContrast, strings.onScreenKeyboard].map(v => ({ value: v, label: v, isChecked: aids.includes(v) }))}
          testID="lock-accessibility"
          trigger={t => <IconButton icon={hand} label={strings.accessibility} isRound {...t} />}
          onAction={toggle}
        />
        <Menu
          label={strings.keyboardLayout}
          align="end"
          entries={strings.layouts.map(v => ({ value: v, label: v, isChecked: v === layout }))}
          testID="lock-layout"
          trigger={t => <Button isPill label={`${strings.keyboardLayout}: ${layout}`} {...t}>{layout}</Button>}
          onAction={setLayout}
        />
        <Menu
          label={strings.power}
          align="end"
          entries={[{ value: "sleep", label: strings.sleep }, { value: "restart", label: strings.restart }, { value: "off", label: strings.shutDown }]}
          testID="lock-power"
          trigger={t => <IconButton icon={power} label={strings.power} isRound {...t} />}
          onAction={() => undefined}
        />
      </Pill>
    </>
  );
};
