// The offer as D242 words it, in the menu bar (T1806): an item before the status items while there
// is something to offer, with a menu of the two answers. It goes with either of them, and after 7
// days by itself.
import type { FC } from "react";
import { IconButton, Menu, type MenuEntry } from "@rouge-kit/components";
import { rotateCcwClock } from "@rouge-kit/icons";
import { plural, t } from "@rouge-kit/intl";
import { tiwi } from "@rouge-kit/style";

//
// Props.
//

interface AppsOfferStatusProps {
  readonly count: number;
  readonly gone: number;
  readonly isInitiallyOpen: boolean;
  readonly testID: string;
  readonly onOpen: () => void;
  readonly onDismiss: () => void;
}

//
// Style.
//

// The item's own ink on the black bar, whatever the screen's appearance; the menu keeps the screen's.
const OnBar = tiwi.view`
  text-white/90
`;

//
// Component.
//

export const AppsOfferStatus: FC<AppsOfferStatusProps> = props => {
  const { count, gone, isInitiallyOpen, testID, onOpen, onDismiss } = props;
  const total = count + gone;
  const stillHere = count === 1 ? t.string`1 of the ${total} apps that were open is still here` : t.string`${count} of the ${total} apps that were open are still here`;
  const removed: MenuEntry[] = gone > 0 ? [{ group: stillHere }] : [];
  const entries: MenuEntry[] = [
    ...removed,
    { value: "open", label: t`${plural(count, { one: "Open Your App Again", other: "Open Your Apps Again" })}` },
    { value: "dismiss", label: t`Not Now` },
  ];

  return (
    <Menu
      label={t`Apps you had open`}
      entries={entries}
      align="end"
      isInitiallyOpen={isInitiallyOpen}
      testID={testID}
      trigger={(
        <OnBar role="none" appearance="dark">
          <IconButton label={t`Apps you had open`} icon={rotateCcwClock} size="small" isBare testID={`${testID}-item`} />
        </OnBar>
      )}
      onAction={value => (value === "open" ? onOpen() : onDismiss())}
    />
  );
};
