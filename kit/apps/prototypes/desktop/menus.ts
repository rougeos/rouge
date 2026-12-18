// Each app's menus, defined once: the global menu bar (layout A) and the menu row in the window
// (layout B) both draw them. An item's value is the action the app runs (Files.tsx `menuRef`);
// items the prototype does not do are disabled.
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
  files: {
    name: files.appName,
    menus: [
      {
        title: s.file,
        entries: [
          { value: "new-window", label: s.newWindow, shortcut: "Mod+N", isDisabled: true },
          { value: "new-folder", label: s.newFolder, shortcut: "Mod+Shift+N" },
          { value: "open", label: s.open, shortcut: "Mod+O" },
          { separator: true },
          { value: "close", label: s.closeWindow, shortcut: "Mod+W", isDisabled: true },
        ],
      },
      edit,
      {
        title: s.view,
        entries: [
          { value: "as-icons", label: s.asIcons, shortcut: "Mod+1", isDisabled: true },
          { value: "as-list", label: s.asList, shortcut: "Mod+2", isChecked: true },
          { value: "as-columns", label: s.asColumns, shortcut: "Mod+3", isDisabled: true },
          { value: "as-gallery", label: s.asGallery, shortcut: "Mod+4", isDisabled: true },
          { separator: true },
          { value: "path-bar", label: s.showPathBar, isDisabled: true },
          { value: "status-bar", label: s.showStatusBar, isDisabled: true },
        ],
      },
      {
        title: s.go,
        entries: [
          { value: "back", label: s.back, shortcut: "Mod+[" },
          { value: "forward", label: s.forward, shortcut: "Mod+]" },
          { value: "enclosing", label: s.enclosingFolder, shortcut: "Mod+Up" },
          { separator: true },
          { value: "place:documents", label: s.documents },
          { value: "place:downloads", label: s.downloads },
          { value: "place:pictures", label: s.pictures },
        ],
      },
      windowMenu,
      help(files.appName),
    ],
  },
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
