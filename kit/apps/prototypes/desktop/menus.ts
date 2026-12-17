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
    { value: "undo", label: s.undo, shortcut: "Mod+Z", disabled: true },
    { value: "redo", label: s.redo, shortcut: "Mod+Shift+Z", disabled: true },
    { separator: true },
    { value: "cut", label: s.cut, shortcut: "Mod+X", disabled: true },
    { value: "copy", label: s.copy, shortcut: "Mod+C", disabled: true },
    { value: "paste", label: s.paste, shortcut: "Mod+V", disabled: true },
    { value: "select-all", label: s.selectAll, shortcut: "Mod+A", disabled: true },
  ],
};

const windowMenu: AppMenu = {
  title: s.window,
  entries: [
    { value: "minimize", label: s.minimize, shortcut: "Mod+M", disabled: true },
    { value: "zoom", label: s.zoom, disabled: true },
    { separator: true },
    { value: "bring-all", label: s.bringAllToFront, disabled: true },
  ],
};

const help = (app: string): AppMenu => ({ title: s.help, entries: [{ value: "help", label: s.help_(app), disabled: true }] });

export const MENUS: Record<AppId, { name: string; menus: AppMenu[] }> = {
  files: {
    name: files.appName,
    menus: [
      {
        title: s.file,
        entries: [
          { value: "new-window", label: s.newWindow, shortcut: "Mod+N", disabled: true },
          { value: "new-folder", label: s.newFolder, shortcut: "Mod+Shift+N" },
          { value: "open", label: s.open, shortcut: "Mod+O" },
          { separator: true },
          { value: "close", label: s.closeWindow, shortcut: "Mod+W", disabled: true },
        ],
      },
      edit,
      {
        title: s.view,
        entries: [
          { value: "as-icons", label: s.asIcons, shortcut: "Mod+1", disabled: true },
          { value: "as-list", label: s.asList, shortcut: "Mod+2", checked: true },
          { value: "as-columns", label: s.asColumns, shortcut: "Mod+3", disabled: true },
          { value: "as-gallery", label: s.asGallery, shortcut: "Mod+4", disabled: true },
          { separator: true },
          { value: "path-bar", label: s.showPathBar, disabled: true },
          { value: "status-bar", label: s.showStatusBar, disabled: true },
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
          { value: "new-message", label: s.newMessage, shortcut: "Mod+N", disabled: true },
          { separator: true },
          { value: "close", label: s.closeWindow, shortcut: "Mod+W", disabled: true },
        ],
      },
      edit,
      {
        title: s.conversation,
        entries: [
          { value: "mark-read", label: s.markAsRead, disabled: true },
          { value: "mark-unread", label: s.markAsUnread, disabled: true },
          { separator: true },
          { value: "delete", label: s.deleteConversation, destructive: true, disabled: true },
        ],
      },
      windowMenu,
      help(messages.appName),
    ],
  },
};
