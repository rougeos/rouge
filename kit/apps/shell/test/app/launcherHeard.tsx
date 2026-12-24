// The launcher's panel as it ships, in an ordinary window over made-up apps, for what a screen reader
// is told of its grid (`assistive.grid`, T1213).
import { useState, type FC } from "react";
import { fake, Fakes, render } from "@rouge-kit/react";
import { LauncherPanel } from "../../../shell-launcher/src/launcherPanel.tsx";
import { useLauncherApps, type LauncherApp } from "../../../shell-launcher/src/useLauncherApps.ts";

//
// Constants.
//

const APPS: readonly LauncherApp[] = ["Files", "Settings", "Task Manager", "Tasks", "Web"].map(name => ({
  id: `org.example.${name.replace(" ", "")}`,
  name,
  icon: undefined,
}));

const FAKES = [fake(useLauncherApps, () => ({ apps: APPS, failed: undefined, start: () => {} }))];

//
// Component.
//

const Heard: FC = () => {
  const [closings, setClosings] = useState(0);

  return (
    <Fakes fakes={FAKES}>
      <LauncherPanel closings={closings} testID="launcher" onClose={() => setClosings(closings + 1)} />
    </Fakes>
  );
};

render(<Heard />);
