// Each app's menus, defined once: the global menu bar (layout A) and the menu row in the window
// (layout B) both draw them. Files' come from its commands (files/commands.ts, T094); Messages'
// are still a list here, every item disabled, until it moves onto commands too.
import type { MenuEntry } from "@rouge-kit/components";
import { strings as s } from "./strings.ts";
import { strings as files } from "../files/strings.ts";
import { strings as messages } from "../messages/strings.ts";

export interface AppMenu {
  title: string;
  entries: MenuEntry[];
}

export type AppId = "files" | "messages";

const edit: AppMenu = {
  title: s.edit,
  entries: [
    { value: "undo", label: s.undo, shortcut: "Mod+Z", isDisabled: true },
    { value: "redo", label: s.redo, shortcut: "Mod+Shift+Z", isDisabled: true },
    { separator: true },
    { value: "cut", label: s.cut, shortcut: "Mod+X", isDisabled: true },
    { value: "copy", label: s.copy, shortcut: "Mod+C", isDisabled: true },
    { value: "paste", label: s.paste, shortcut: "Mod+V", isDisabled: true },
    { value: "select-all", label: s.selectAll, shortcut: "Mod+A", isDisabled: true },
  ],
};

const windowMenu: AppMenu = {
  title: s.window,
  entries: [
    { value: "minimize", label: s.minimize, shortcut: "Mod+M", isDisabled: true },
    { value: "zoom", label: s.zoom, isDisabled: true },
    { separator: true },
    { value: "bring-all", label: s.bringAllToFront, isDisabled: true },
  ],
};

const help = (app: string): AppMenu => ({ title: s.help, entries: [{ value: "help", label: s.help_(app), isDisabled: true }] });

export const MENUS: Record<AppId, { name: string; menus: AppMenu[] }> = {
  // Files declares its menus with its commands (files/commands.ts); the desktop draws them from
  // its registry (desktop.tsx, CommandMenuBar).
  files: { name: files.appName, menus: [] },
  messages: {
    name: messages.appName,
    menus: [
      {
        title: s.file,
        entries: [
          { value: "new-message", label: s.newMessage, shortcut: "Mod+N", isDisabled: true },
          { separator: true },
          { value: "close", label: s.closeWindow, shortcut: "Mod+W", isDisabled: true },
        ],
      },
      edit,
      {
        title: s.conversation,
        entries: [
          { value: "mark-read", label: s.markAsRead, isDisabled: true },
          { value: "mark-unread", label: s.markAsUnread, isDisabled: true },
          { separator: true },
          { value: "delete", label: s.deleteConversation, isDestructive: true, isDisabled: true },
        ],
      },
      windowMenu,
      help(messages.appName),
    ],
  },
};
