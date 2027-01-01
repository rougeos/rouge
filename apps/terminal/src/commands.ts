import { command, item, role, separator } from "@rouge-kit/commands";
import { t } from "@rouge-kit/intl";

export const NewTab = command("file.newTab", { title: t`New Tab` });
export const NewSession = command("file.newSession", { title: t`New Session` });
export const Refresh = command("file.refresh", { title: t`Refresh Sessions` });
export const ClearHistory = command("edit.clearHistory", { title: t`Clear History` });

// The Edit menu, in the menu bar and over a shell.
export const EDIT_TITLE = t({ context: "menu title" })`Edit`;
export const EDIT_ITEMS = [role("copy"), role("paste"), role("selectAll"), separator, item(ClearHistory)];
