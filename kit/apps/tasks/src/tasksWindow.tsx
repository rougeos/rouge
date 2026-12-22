// The Tasks app in the drawn window frame, at a size: the canvas's entries (tasksView.tsx is the
// app's own window).
import type { FC } from "react";
import { CommandWindow, useCommandRegistry } from "@rouge-kit/commands";
import { WindowContent, WindowFrame } from "@rouge-kit/components";
import { TASKS_KEYMAP } from "./commands.ts";
import { t } from "@rouge-kit/intl";
import { TasksBody } from "./tasksBody.tsx";
import { TasksToolbar } from "./tasksToolbar.tsx";
import { useTasks } from "./tasks-state.ts";
import type { TasksProps } from "./tasksView.tsx";

//
// Props.
//

export interface TasksWindowProps extends TasksProps {
  readonly width?: number;
  readonly height?: number;
  readonly isActive?: boolean;
}

//
// Component.
//

/** The app in the drawn window frame, at a size: the canvas's entries. */
export const TasksWindow: FC<TasksWindowProps> = props => {
  const { folder, now, offset = 0, panels = "two", reportsLayout = "stacked", width = 1100, height = 640, isActive = true, testID = "tasks", onAnswer, onCreate, onReply, onPreview } = props;
  const s = useTasks(props);
  const registry = useCommandRegistry(TASKS_KEYMAP);
  return (
    <CommandWindow registry={registry} isActive={isActive}>
      <WindowFrame title={t`Tasks`} isActive={isActive} width={width} height={height} testID={testID} layout="unified"
        toolbar={<TasksToolbar state={s} testID={testID} />}>
        <TasksBody s={s} folder={folder} now={now} offset={offset} panels={panels} reportsLayout={reportsLayout} testID={testID}
          card={(c, id) => <WindowContent testID={id}>{c}</WindowContent>} onAnswer={onAnswer} onCreate={onCreate} onReply={onReply} onPreview={onPreview} />
      </WindowFrame>
    </CommandWindow>
  );
};
