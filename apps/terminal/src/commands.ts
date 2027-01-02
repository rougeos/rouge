import { command, item, role, separator } from "@rouge-kit/commands";
import { t } from "@rouge-kit/intl";

export const NewTab = command("file.newTab", { title: t`New Tab` });
export const NewSession = command("file.newSession", { title: t`New Session` });
export const Refresh = command("file.refresh", { title: t`Refresh Sessions` });
// One step of closing: the pane in use, its tab, and at last the window, which is its own title.
export const Close = command("file.close", { title: t`Close Window` });
export const ShowPreviousTab = command("window.showPreviousTab", { title: t`Show Previous Tab` });
export const ShowNextTab = command("window.showNextTab", { title: t`Show Next Tab` });
export const ClearHistory = command("edit.clearHistory", { title: t`Clear History` });

// The Edit menu, in the menu bar and over a shell.
export const EDIT_TITLE = t({ context: "menu title" })`Edit`;
export const EDIT_ITEMS = [role("copy"), role("paste"), role("selectAll"), separator, item(ClearHistory)];
