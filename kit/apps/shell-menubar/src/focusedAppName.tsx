// The name of the app whose window has the focus, at the bar's start, in the bar's semibold (the
// prototype's `AppName`: a 24 pt box with 8 pt sides). Nothing when no window has the focus, or
// when the bar cannot know (no feed from the compositor).
//
// An app id is not a name people read. For this early version the bar keeps its own small table
// of our apps' names, the `name` of each app's declaration (its package.json's `kit` section);
// an app outside it is shown by its id as the window gave it, which is true if not pretty. The
// table goes when an app's declared name reaches the shell (from its installed declaration, or
// from a desktop file for an app that is not ours).
//
// The id is the window's claim, not a fact: any client may set any app id on its window, ours
// included, and the bar only shows it. Nothing is decided from it (no trust, no action), and it is
// drawn in a text element of its own, a paragraph laid out alone, never a run inside another text:
// whatever its characters, it cannot change the direction or the order of its neighbours. The
// compositor also strips control characters and the bidirectional controls from it (T431).
import type { FC } from "react";
import { Row } from "@rouge-kit/components";
import { t, type Text } from "@rouge-kit/intl";
import { tiwi } from "@rouge-kit/style";
import { useFocusedApp } from "./useFocusedApp.ts";

//
// Constants.
//

/** Our apps' names by id: every app the image ships with a window (Files, Tasks, the demo and the
 *  Messages prototype; the bar's check holds them, T613), and the template a new app starts
 *  from. The prototypes of Files and Messages are shown by the names their apps will have. */
const APP_NAMES: Readonly<Record<string, Text>> = {
  "com.rougeos.Files": t`Files`,
  "com.rougeos.Tasks": t`Tasks`,
  "com.rougeos.Demo": t`Demo`,
  "com.rougeos.Template": t`Template`,
  "com.rougeos.prototypes.Files": t`Files`,
  "com.rougeos.prototypes.Messages": t`Messages`,
};

//
// Style.
//

// Clipped: a name drawn from a pile of combining marks must not draw over its neighbours.
const NameBox = tiwi(Row)`
  items-center
  h-6
  px-2
  overflow-hidden
`;

const Name = tiwi.text`
  text-xs
  font-semibold
  text-white/90
  truncate
`;

//
// Component.
//

export const FocusedAppName: FC = () => {
  const { app } = useFocusedApp();

  return app === undefined ? undefined : (
    <NameBox role="none">
      <Name testID="menu-bar-app-name">{APP_NAMES[app.appId] ?? app.appId}</Name>
    </NameBox>
  );
};
