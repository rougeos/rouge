// The Tasks app's commands, declared once (kit/docs/commands.md), with the shortcut of each beside
// it. Each window has a registry over this table (tasksView.tsx, tasksWindow.tsx); the behaviour
// is registered by whatever part is on screen: Send Answer by the answer's form (choice.tsx), while
// it is shown, enabled exactly when its Send button is (T336).
import { command, defineShortcuts } from "@rouge-kit/commands";
import { t } from "@rouge-kit/intl";

//
// Constants.
//

export const SendAnswer = command("answer.send", { title: t`Send Answer` });

/** Command-Return (Control-Return outside macOS), as a multi-line field submits. */
export const TASKS_KEYMAP = defineShortcuts([SendAnswer], {
  "answer.send": "Mod+Enter",
});
