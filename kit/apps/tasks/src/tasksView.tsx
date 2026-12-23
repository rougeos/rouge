// The Tasks app (specs/14-task-board.md): a sidebar of lists (the owner's inbox, all tasks, one
// list per area), the selected list's tasks, grouped by status, and the selected task's details
// beside it. Tasks are changed by agents through tools/task, or in an editor; the changes made from
// the window (the owner's answer to a question, a new task) are written by tools/task too
// (choice.tsx, newTaskDialog.tsx). The
// window follows the folder (folder.ts) through live queries on the in-memory database (store.ts),
// so a change to a file is one pass of the interface: its row moves, the counts change and the
// details redraw in the same frame.
//
// `TasksView` (tasksView.tsx) is the app's own window (WindowFrame's `isAppWindow`: opened without its title bar,
// the window's own controls where the drawn lights are); `TasksWindow` (tasksWindow.tsx) puts it in the drawn window
// frame, at a size, for the canvas. Both in the unified window layout the Files and Messages
// prototypes use (windowFrame.tsx): the toolbar and the sidebar on the window's chrome tone with no
// lines, the task list and the details on the content card, the list's end edge a line. Each has
// its window's command registry (commands.ts).
import type { FC } from "react";
import { CommandWindow, useCommandRegistry } from "@rouge-kit/commands";
import { WindowContent, WindowFrame } from "@rouge-kit/components";
import { TASKS_KEYMAP } from "./commands.ts";
import { t } from "@rouge-kit/intl";
import { TasksBody } from "./tasksBody.tsx";
import { TasksToolbar } from "./tasksToolbar.tsx";
import type { Answerer } from "./choice.ts";
import type { Creator } from "./folder.ts";
import type { Previewer } from "./preview.ts";
import type { Replier } from "./thread.ts";
import type { Filter, View } from "./store.ts";
import { useTasks, type Panels, type SidebarTrial } from "./tasks-state.ts";

//
// Props.
//

export interface TasksProps {
  /** The folder's key in the database (its path in the app). */
  readonly folder: string;
  readonly now: Date;
  /** The zone times are shown in, minutes east of UTC. */
  readonly offset?: number;
  /** The list shown first; default: the inbox when something waits on the owner, else all tasks. */
  readonly initialView?: View;
  /** The file selected first; default: the first task of the list as drawn, below the files that
   *  need attention. */
  readonly start?: string | null;
  readonly initialSearch?: string;
  readonly initialFilter?: Filter;
  /** The day of reports selected first (`2026-12-21`); default: the newest. */
  readonly initialDay?: string;
  /** The area whose report is shown first; default: the first area that wrote one that day. */
  readonly initialReportArea?: string;
  /** Writes the owner's answer to a question (tools/task answer); none: the form cannot send. */
  /** The task list and the details as two cards (default) or one card with a line between. */
  readonly panels?: Panels;
  /** Previews only: the design round's compare of the sidebar (T539, under trial). */
  readonly sidebar?: SidebarTrial;
  /** Previews only: New Task open. */
  readonly isNewTaskInitiallyOpen?: boolean;
  readonly testID?: string;
  readonly onAnswer?: Answerer;
  /** Creates a task (tools/task new); none: New Task cannot send. */
  readonly onCreate?: Creator;
  /** Writes the owner's message in a design round's thread (tools/task thread owner); none: the field cannot send. */
  readonly onReply?: Replier;
  /** Opens a task's preview (preview.ts); none: the button is disabled. */
  readonly onPreview?: Previewer;
}

//
// Component.
//

/** The app in its own window: the frame fills it, and the window's own controls sit where the
 *  drawn frame's lights are (WindowFrame's `isAppWindow`). */
export const TasksView: FC<TasksProps> = props => {
  const { folder, now, offset = 0, panels = "two", sidebar = "aligned", testID = "tasks", onAnswer, onCreate, onReply, onPreview } = props;
  const s = useTasks(props);
  const registry = useCommandRegistry(TASKS_KEYMAP);
  return (
    <CommandWindow registry={registry}>
      <WindowFrame title={t`Tasks`} isAppWindow testID={testID} layout="unified" toolbar={<TasksToolbar state={s} testID={testID} />}>
        <TasksBody s={s} folder={folder} now={now} offset={offset} panels={panels} sidebar={sidebar} testID={testID}
          card={(c, id) => <WindowContent testID={id}>{c}</WindowContent>} onAnswer={onAnswer} onCreate={onCreate} onReply={onReply} onPreview={onPreview} />
      </WindowFrame>
    </CommandWindow>
  );
};

