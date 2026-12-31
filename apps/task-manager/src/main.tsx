import { render } from "@rouge-kit/react";
import { forceQuit, quit } from "@rouge-kit/system";
import { TaskManager } from "./taskManager.tsx";
import { openWindowState } from "./useTaskManagerWindow.ts";

render(<TaskManager saved={await openWindowState()} actions={{ quit, forceQuit }} isAppWindow testID="taskManager" />);
