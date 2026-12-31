import { command } from "@rouge-kit/commands";
import { t } from "@rouge-kit/intl";

export const NewTab = command("file.newTab", { title: t`New Tab` });
export const NewSession = command("file.newSession", { title: t`New Session` });
export const Refresh = command("file.refresh", { title: t`Refresh Sessions` });
export const ClearHistory = command("edit.clearHistory", { title: t`Clear History` });
