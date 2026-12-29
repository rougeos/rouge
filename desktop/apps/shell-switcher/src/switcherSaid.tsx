// What a screen reader is told of the row of apps: that it opened, and the app at each Tab. The row takes
// no focus, so both are announced. It stands in the menu bar's surface (apps/shell-menubar), which is
// there from the start: in the row's own, which comes with it, nothing is said for its first second.
import { useEffect, useState, type FC } from "react";
import { t, type Text } from "@rouge-kit/intl";
import { tiwi } from "@rouge-kit/style";
import { cleaned } from "@rouge-kit/system";
import { useSwitcher } from "./useSwitcher.ts";

//
// Constants.
//

// A reader says every announcement after the one before, and nothing here can stop it. So a name is told
// once the choice has rested on it this long, and those passed over sooner are never told.
const REST_MS = 250;

//
// Style.
//

// Read by assistive technology alone: a status is announced as it is added.
const Said = tiwi.view`
  absolute
  w-px
  h-px
`;

//
// Component.
//

export const SwitcherSaid: FC = () => {
  const { choice } = useSwitcher();
  const selected = choice?.selected;
  const item = choice?.items[choice.selected];
  const name = item === undefined ? undefined : cleaned(String(item.name));
  const [said, setSaid] = useState<{ readonly count: number; readonly text: Text } | undefined>(undefined);

  useEffect(() => {
    if (name === undefined) {
      setSaid(undefined);
      return;
    }
    const rest = setTimeout(() => setSaid(before => ({ count: (before?.count ?? 0) + 1, text: before ? name : t`Switch Apps: ${name}` })), REST_MS);
    return () => clearTimeout(rest);
  }, [selected, name]);

  return said ? <Said key={said.count} role="status" aria-label={said.text} /> : null;
};
