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
  const removed: MenuEntry[] = gone > 0 ? [{ group: t.string`${plural(gone, { one: "One app has since been removed", other: "# apps have since been removed" })}` }] : [];
  const entries: MenuEntry[] = [
    ...removed,
    { value: "open", label: t`${plural(count, { one: "Open the App You Had", other: "Open the Apps You Had" })}` },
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
