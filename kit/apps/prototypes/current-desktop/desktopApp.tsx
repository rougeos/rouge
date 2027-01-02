// The app in one of the current desktop's windows: its real component over the fake data of its own
// canvas entry. Each has its own <Fakes>, so that one app's never reach another or the shell.
import type { FC } from "react";
import { Notes } from "../../../../apps/notes/src/notes.tsx";
import { MANY } from "../../../../apps/app-store/src/appStore.canvas.tsx";
import { AppStore } from "../../../../apps/app-store/src/appStore.tsx";
import { LIST, SampleFiles } from "../../../../apps/files/src/files.canvas.tsx";
import { IMAGE } from "../../../../apps/preview/src/preview.canvas.tsx";
import { Preview } from "../../../../apps/preview/src/preview.tsx";
import { RUNNING } from "../../../../apps/task-manager/src/taskManager.canvas.tsx";
import { TaskManager } from "../../../../apps/task-manager/src/taskManager.tsx";
import { SAMPLE, SESSIONS } from "../../../../apps/terminal/src/terminal.canvas.tsx";
import { Terminal } from "../../../../apps/terminal/src/terminal.tsx";
import { fake, Fakes, type Fake } from "@rouge-kit/react";
import { useFileOpening } from "../../../../apps/files/src/useFileOpening.ts";
import type { DesktopAppId } from "./desktopApps.ts";

//
// Constants.
//

// A folder opens in Files itself. A file opens nothing: there is none behind its name.
const FILES: readonly Fake[] = [fake(useFileOpening, () => ({
  hasFileOpening: true, canOpenSelection: false, problem: undefined, question: undefined, isOpening: false,
  chosen: () => {}, done: () => {}, open: () => {}, openSelection: () => {}, openWith: () => {}, dismiss: () => {},
}))];

//
// Props.
//

interface DesktopAppProps {
  readonly id: DesktopAppId;
}

//
// Component.
//

export const DesktopApp: FC<DesktopAppProps> = props => {
  const { id } = props;

  switch (id) {
    case "files":
      return <Fakes fakes={FILES}><SampleFiles initial={LIST} size={[980, 600]} /></Fakes>;
    case "notes":
      return <Notes width={860} height={550} testID="notes" />;
    case "software":
      return <Fakes fakes={MANY}><AppStore width={1024} height={724} testID="appStore" /></Fakes>;
    case "terminal":
      return <Fakes fakes={SAMPLE}><Terminal defaultLayout={{ sessions: SESSIONS, selected: "web:site" }} /></Fakes>;
    case "taskManager":
      return <Fakes fakes={RUNNING}><TaskManager testID="taskManager" /></Fakes>;
    case "preview":
      return <Fakes fakes={IMAGE}><Preview path="/Pictures/Last light.svg" contentSize={{ width: 864, height: 540 }} testID="preview-image" /></Fakes>;
  }
};
