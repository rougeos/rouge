// The name of the app whose window has the focus, at the bar's start, in the bar's semibold (the
// prototype's `AppName`: a 24 pt box with 8 pt sides). Nothing when no window has the focus, or
// when the bar cannot know (no feed from the compositor).
//
// An app id is not a name people read. For this early version the bar keeps its own small table
// of our apps' names, the `name` of each app's declaration (its package.json's `kit` section);
// an app outside it is shown by its id as the window gave it, which is true if not pretty. The
// table goes when an app's declared name reaches the shell (from its installed declaration, or
// from a desktop file for an app that is not ours).
import type { FC } from "react";
import { Row } from "@rouge-kit/components";
import { t, type Text } from "@rouge-kit/intl";
import { tiwi } from "@rouge-kit/style";
import { useFocusedApp } from "./useFocusedApp.ts";

//
// Constants.
//

/** Our apps' names by id. The prototypes of Files and Messages are shown by the names their
 *  apps will have. */
const APP_NAMES: Readonly<Record<string, Text>> = {
  "io.rouge.Tasks": t`Tasks`,
  "io.rouge.Demo": t`Demo`,
  "io.rouge.Template": t`Template`,
  "io.rouge.prototypes.Files": t`Files`,
  "io.rouge.prototypes.Messages": t`Messages`,
};

//
// Style.
//

const NameBox = tiwi(Row)`
  items-center
  h-6
  px-2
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
