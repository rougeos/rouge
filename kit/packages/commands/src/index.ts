// @rouge-kit/commands: commands declared once, the shortcut table beside them, the scopes that
// handle them, and menus as data over them (kit/docs/commands.md).
export { command, input, titleOf, type Command, type CommandDeclaration, type CommandId, type IdsOf, type InputArgs, type InputOf, type InputType, type TakesInput } from "./command.ts";
export { currentPlatform, formatShortcut, KEY_WORDS, parseStroke, shortcutKeys, shortcutOfKeys, strokeText, type Modifier, type Platform, type Stroke } from "./notation.ts";
export { matches, strokeOf, type StrokeSpec } from "./stroke.ts";
export { defineShortcuts, type AlternateTable, type Keymap, type ShortcutEntry, type ShortcutTable, type Strokes } from "./shortcuts.ts";
export { ActualSize, Find, Reload, ToggleSidebar, ZoomIn, ZoomOut, ZoomToFit, SHARED_ALTERNATES, SHARED_SHORTCUTS } from "./standard.ts";
export { Back, CloseQuickLook, CloseWindow, Copy, Cut, Forward, Hide, Minimize, NextPage, Paste, PreviousPage, Quit, Redo, SelectAll, Settings, ShowQuickLook, Undo, Zoom, STANDARD_ALTERNATES, STANDARD_COMMANDS, STANDARD_SHORTCUTS } from "./standard.ts";
export { item, itemAt, valueOf, role, separator, submenu, ROLE_COMMANDS, type ItemOptions, type MenuBarMenu, type MenuItem, type MenuRole, type PublishedMenuItem, type ResolvedMenuItem } from "./menu.ts";
export { CommandRegistry, CommandScopeNode, type CommandConflict, type CommandErrorKind, type CommandErrorRecord, type CommandState, type CommandsDocument, type HandlerState, type Registration, type RegistryOptions } from "./registry.ts";
export { CommandPlaceContext, useCommand, useCommandHandler, useCommandPlace, useCommandRegistry, useRegistryVersion, type CommandControl, type CommandPlace } from "./hooks.ts";
export { CommandWindow, FrontWindowContext, type CommandWindowProps } from "./commandWindow.tsx";
export { CommandScope, type CommandScopeProps } from "./commandScope.tsx";
