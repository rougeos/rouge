// The Files prototype's commands, declared once (kit/docs/commands.md): what it can do, the
// shortcut of each beside it (Finder's, read on macOS for T081), its menu bar and its context
// menu. Its keys, the desktop's global menu bar and the table's context menu are all built from
// here, so a shortcut and its menu item cannot disagree. The behaviour is in files.tsx, where the
// window registers a handler for each command it can do.
import {
  command, defineShortcuts, input, item, role, separator, submenu, STANDARD_ALTERNATES, STANDARD_COMMANDS, STANDARD_SHORTCUTS,
  type MenuBarMenu, type MenuItem,
} from "@rouge-kit/commands";

//
// Types.
//

/** The places the sidebar and the Go menu name. */
export type FilesPlace = "home" | "desktop" | "documents" | "downloads" | "pictures" | "music" | "applications" | "disk" | "backup";

//
// Constants.
//

export const NewWindow = command("file.new-window", { title: "New Window" });
export const NewFolder = command("file.new-folder", { title: "New Folder" });
export const Open = command("file.open", { title: "Open" });
export const AsIcons = command("view.as-icons", { title: "As Icons" });
export const AsList = command("view.as-list", { title: "As List" });
export const AsColumns = command("view.as-columns", { title: "As Columns" });
export const AsGallery = command("view.as-gallery", { title: "As Gallery" });
export const ShowPathBar = command("view.path-bar", { title: "Show Path Bar" });
export const ShowStatusBar = command("view.status-bar", { title: "Show Status Bar" });
export const Back = command("go.back", { title: "Back" });
export const Forward = command("go.forward", { title: "Forward" });
export const EnclosingFolder = command("go.enclosing-folder", { title: "Enclosing Folder" });
export const GoToPlace = command("go.place", { title: "Go to Place", input: input<{ readonly place: FilesPlace }>() });
export const BringAllToFront = command("window.bring-all-to-front", { title: "Bring All to Front" });
export const FilesHelp = command("help.files", { title: "Files Help" });

export const FILES_COMMANDS = [
  ...STANDARD_COMMANDS, NewWindow, NewFolder, Open, AsIcons, AsList, AsColumns, AsGallery, ShowPathBar, ShowStatusBar,
  Back, Forward, EnclosingFolder, GoToPlace, BringAllToFront, FilesHelp,
] as const;

/** Every command has an entry: the types say which one is missing. */
export const FILES_KEYMAP = defineShortcuts(FILES_COMMANDS, {
  ...STANDARD_SHORTCUTS,
  "file.new-window": "Mod+N",
  "file.new-folder": "Mod+Shift+N",
  "file.open": "Mod+O",
  "view.as-icons": "Mod+1",
  "view.as-list": "Mod+2",
  "view.as-columns": "Mod+3",
  "view.as-gallery": "Mod+4",
  "view.path-bar": "none",
  "view.status-bar": "none",
  "go.back": "Mod+[",
  "go.forward": "Mod+]",
  "go.enclosing-folder": "Mod+Up",
  "go.place": "none",
  "window.bring-all-to-front": "none",
  "help.files": "none",
}, {
  ...STANDARD_ALTERNATES,
  // Finder opens with Command-Down as well as Command-O.
  "file.open": "Mod+Down",
});

/** The menu bar: the desktop's global bar draws it (D80). */
export const FILES_MENUS: readonly MenuBarMenu[] = [
  {
    title: "File", items: [
      item(NewWindow),
      item(NewFolder),
      item(Open),
      separator,
      role("close"),
    ],
  },
  {
    title: "Edit", items: [
      role("undo"),
      role("redo"),
      separator,
      role("cut"),
      role("copy"),
      role("paste"),
      role("select-all"),
    ],
  },
  {
    title: "View", items: [
      item(AsIcons),
      item(AsList),
      item(AsColumns),
      item(AsGallery),
      separator,
      item(ShowPathBar),
      item(ShowStatusBar),
    ],
  },
  {
    title: "Go", items: [
      item(Back),
      item(Forward),
      item(EnclosingFolder),
      separator,
      item(GoToPlace, { input: { place: "documents" }, title: "Documents" }),
      item(GoToPlace, { input: { place: "downloads" }, title: "Downloads" }),
      item(GoToPlace, { input: { place: "pictures" }, title: "Pictures" }),
    ],
  },
  {
    title: "Window", items: [
      role("minimize"),
      role("zoom"),
      separator,
      item(BringAllToFront),
    ],
  },
  { title: "Help", items: [item(FilesHelp)] },
];

/** The table's context menu. */
export const FILES_CONTEXT_MENU: readonly MenuItem[] = [
  item(Open),
  separator,
  item(NewFolder),
  separator,
  role("copy"),
  submenu("Go", [item(Back), item(Forward), item(EnclosingFolder)]),
];
