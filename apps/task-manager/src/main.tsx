import { render } from "@rouge-kit/react";
import { TaskManager } from "./taskManager.tsx";
import { openWindowState } from "./useTaskManagerWindow.ts";

render(<TaskManager saved={await openWindowState()} isAppWindow testID="taskManager" />);
