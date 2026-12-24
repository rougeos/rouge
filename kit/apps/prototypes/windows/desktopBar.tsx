// The menu bar of the window animations' desktop (T1116): the real one (apps/shell-menubar), over
// fakes of what it reads from the system.
import { memo, type FC } from "react";
import { fake, Fakes, type Fake } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { TopBar } from "../../shell-menubar/src/topBar.tsx";
import { useAppName } from "../../shell-menubar/src/useAppName.ts";
import { useBattery } from "../../shell-menubar/src/useBattery.ts";
import { useClock } from "../../shell-menubar/src/useClock.ts";
import { useFocusedApp } from "../../shell-menubar/src/useFocusedApp.ts";
import { NOW } from "../messages/fixture.ts";

//
// Constants.
//

const NAMES = { files: "Files", messages: "Messages" };

const fakesFor = (app: keyof typeof NAMES): readonly Fake[] => [
  fake(useFocusedApp, () => ({ app: { appId: app, title: NAMES[app] } })),
  fake(useAppName, () => ({ name: NAMES[app] })),
  fake(useClock, () => ({ now: Date.parse(NOW), offset: 0 })),
  fake(useBattery, () => ({ battery: { level: 82, state: "discharging" } })),
];
const FAKES = { files: fakesFor("files"), messages: fakesFor("messages") };

//
// Props.
//

interface DesktopBarProps {
  readonly app: keyof typeof NAMES;
}

//
// Style.
//

const Place = tiwi.view`
  absolute
  top-0
  inset-x-0
`;

//
// Component.
//

export const DesktopBar: FC<DesktopBarProps> = memo(props => {
  const { app } = props;
  return (
    <Place role="none">
      <Fakes fakes={FAKES[app]}>
        <TopBar />
      </Fakes>
    </Place>
  );
});
