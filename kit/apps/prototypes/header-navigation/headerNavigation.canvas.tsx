// The header navigation on the canvas (T545). The first entry is a window to use, with a panel of controls
// at its left for the two spacings still open (headerControls.tsx). The app in it is Settings, opened on a
// page long enough to scroll, or Messages, with the same header. The second entry has the two under a Files
// window, whose title and search field they follow. Each entry gets a new database from the fixtures when
// it is opened; the place each Settings window shows is a row in it.
//
// Knobs (for agents; the panel sets the same ones): app, and settings and messages, each app's spacing.
// They live outside the entry, so a reload of this code keeps what the panel was set to.
import type { FC } from "react";
import { entry, knob, setKnobs, useKnobs } from "@rouge-kit/canvas";
import { tiwi } from "@rouge-kit/style";
import { Column, Row } from "@rouge-kit/components";
import { Files } from "../files/files.tsx";
import { FIXTURE as FILES } from "../files/fixture.ts";
import { Messages } from "../messages/messages.tsx";
import { FIXTURE as MESSAGES, NOW } from "../messages/fixture.ts";
import { HeaderControls, type HeaderApp } from "./headerControls.tsx";
import { BUTTON_GAP, MESSAGES_INSET, SETTINGS_INSET, type HeaderSpacing } from "./headerSpacing.ts";
import { NavigationWindow } from "./navigationWindow.tsx";
import type { PagePath } from "./usePagePlace.ts";

//
// Constants.
//

const GROUP = "Prototypes/Header navigation";

const FIXTURE = `CREATE TABLE page_places (window TEXT PRIMARY KEY, stack TEXT NOT NULL, at INTEGER NOT NULL);\n${MESSAGES}\n${FILES}`;

/** Where the Settings windows have been when they open, so that Back has somewhere to go. */
const START: readonly PagePath[] = [["network"], ["network", "wifi"], ["network", "wifi", "net-home"]];

const SETTINGS_SPACING: HeaderSpacing = { buttonGap: BUTTON_GAP, panelInset: SETTINGS_INSET };
const MESSAGES_SPACING: HeaderSpacing = { buttonGap: BUTTON_GAP, panelInset: MESSAGES_INSET };

const NOTE = "Try: DNS Servers, then Back and Forward; an area in the sidebar, then Back; Command-[ and Command-], or a mouse's back and forward buttons. What is fake: every page, value and conversation is made up, and the two buttons before the search field do nothing.";

//
// Style.
//

const Stage = tiwi(Row)`
  gap-6
`;

const WindowColumn = tiwi(Column)`
  gap-4
`;

const Stack = tiwi(Column)`
  gap-8
`;

const Note = tiwi.text`
  w-[940px]
  text-xs
  text-secondary
  whitespace-normal
`;

//
// Entries.
//

const Compare: FC = () => {
  const { app, settings, messages } = useKnobs({
    app: knob<HeaderApp>("settings", ["settings", "messages"]),
    settings: knob<HeaderSpacing>(SETTINGS_SPACING),
    messages: knob<HeaderSpacing>(MESSAGES_SPACING),
  });

  return (
    <Stage role="none">
      <HeaderControls app={app} spacing={app === "settings" ? settings : messages} testID="hn-controls"
        onApp={(a) => setKnobs({ app: a })} onSpacing={(s) => setKnobs(app === "settings" ? { settings: s } : { messages: s })} />
      <WindowColumn role="none">
        {app === "settings" ? (
          <NavigationWindow spacing={settings} windowId="compare" start={START} width={940} height={640} testID="hn" />
        ) : (
          <Messages headerPreview={messages} width={940} height={640} testID="hn-messages" />
        )}
        <Note>{NOTE}</Note>
      </WindowColumn>
    </Stage>
  );
};

export const HeaderNavigationCompare = entry("Header navigation (compare)", () => <Compare />,
  { group: GROUP, size: [1276, 860], db: FIXTURE, now: NOW, keywords: ["back", "forward", "settings", "messages", "toolbar"] });

export const HeaderNavigationFiles = entry("Header navigation: beside Files (compare)", () => (
  <Stack role="none">
    <Files width={800} height={300} testID="hn-files" />
    <NavigationWindow spacing={SETTINGS_SPACING} windowId="files" start={START} width={800} height={300} testID="hn-settings" />
    <Messages headerPreview={MESSAGES_SPACING} width={800} height={300} testID="hn-messages" />
  </Stack>
), { group: GROUP, size: [848, 1020], db: FIXTURE, now: NOW, keywords: ["back", "forward", "files", "settings", "messages", "toolbar"] });
