// The Tasks app's commands, declared once (kit/docs/commands.md), with the shortcut of each beside
// it and the app's menu. Each window has a registry over this table (tasksView.tsx,
// tasksWindow.tsx); the behaviour is registered by whatever part is on screen: New Task by the
// toolbar, Send Answer by the answer's form (choice.tsx) and Send Message to Agent by the thread's
// field (threadComposer.tsx), while shown, enabled exactly when its button is (T336, T468). The
// window draws no menu bar: the menu is published for a shell's (D80).
import { command, defineShortcuts, item, separator, type MenuBarMenu } from "@rouge-kit/commands";
import { t } from "@rouge-kit/intl";

//
// Constants.
//

export const NewTask = command("task.new", { title: t`New Task` });
export const SendAnswer = command("answer.send", { title: t`Send Answer` });
export const SendThreadMessage = command("thread.send", { title: t`Send Message to Agent` });

/** Command-Return (Control-Return outside macOS), as a multi-line field submits. In the thread's
 *  field it is the field's own, which sends the message. */
export const TASKS_KEYMAP = defineShortcuts([NewTask, SendAnswer, SendThreadMessage], {
  "task.new": "none",
  "answer.send": "Mod+Enter",
  "thread.send": "none",
});

export const TASKS_MENUS: readonly MenuBarMenu[] = [
  { title: t`File`, items: [item(NewTask), separator, item(SendAnswer), item(SendThreadMessage)] },
];
