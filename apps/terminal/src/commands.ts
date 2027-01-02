import { command, item, role, separator } from "@rouge-kit/commands";
import { t } from "@rouge-kit/intl";

export const NewTab = command("file.newTab", { title: t`New Tab` });
export const NewSession = command("file.newSession", { title: t`New Session` });
export const Refresh = command("file.refresh", { title: t`Refresh Sessions` });
// One step of closing: the pane in use, its tab, and at last the window, which is its own title.
export const Close = command("file.close", { title: t`Close Window` });
// Left and right are the screen's. Where a language is read from the right, the tab at the left is
// the next one, and the handler of each says so (workspace.tsx).
export const ShowPreviousTab = command("window.showPreviousTab", { title: t`Show Previous Tab` });
export const ShowNextTab = command("window.showNextTab", { title: t`Show Next Tab` });
export const SelectPaneAbove = command("view.selectPaneAbove", { title: t`Select Pane Above` });
export const SelectPaneBelow = command("view.selectPaneBelow", { title: t`Select Pane Below` });
export const SelectPaneLeft = command("view.selectPaneLeft", { title: t`Select Pane to the Left` });
export const SelectPaneRight = command("view.selectPaneRight", { title: t`Select Pane to the Right` });
export const ClearHistory = command("edit.clearHistory", { title: t`Clear History` });

// The Edit menu, in the menu bar and over a shell.
export const EDIT_TITLE = t({ context: "menu title" })`Edit`;
export const EDIT_ITEMS = [role("copy"), role("paste"), role("selectAll"), separator, item(ClearHistory)];
