// The name of the app whose window has the focus, at the bar's start, in the bar's semibold (the
// prototype's `AppName`: a 24 pt box with 8 pt sides). Nothing when no window has the focus, or
// when the bar cannot know (no feed from the compositor).
//
// The name is what the app installed says (useAppName.ts), or the id. An app in a sandbox has the id
// its sandbox gave (T2065). Otherwise both are claims, not facts: a program in no sandbox may set any
// app id on its window, ours included, and any process of the person may install an entry (an id the
// image names keeps the image's name). So nothing is decided from it (no trust, no action), and it is
// drawn in a text element of its own, a paragraph laid out alone, never a run inside another text:
// whatever its characters, it cannot change the direction or the order of its neighbours. The
// compositor strips control characters and the bidirectional controls from an id (T431), the system
// helper from a name.
import type { FC } from "react";
import { Row } from "@rouge-kit/components";
import { tiwi } from "@rouge-kit/style";
import { useAppName } from "./useAppName.ts";
import { useFocusedApp } from "./useFocusedApp.ts";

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
  const { name } = useAppName(app?.appId);

  return name === undefined ? undefined : (
    <NameBox role="none">
      <Name testID="menu-bar-app-name">{name}</Name>
    </NameBox>
  );
};
