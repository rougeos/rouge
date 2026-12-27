// The Messages prototype's commands, declared once (kit/docs/commands.md): the shortcut of each
// beside it, and its menu bar, which the desktop prototype draws (D80). Only Send does anything:
// the others are named in the menus and, with no handler, are drawn disabled.
import {
  CloseWindow, command, defineShortcuts, item, role, separator, STANDARD_ALTERNATES, STANDARD_COMMANDS, STANDARD_SHORTCUTS,
  type MenuBarMenu,
} from "@rouge-kit/commands";
import { t } from "@rouge-kit/intl";
import { BringAllToFront } from "../files/commands.ts";

//
// Constants.
//

export const NewMessage = command("file.newMessage", { title: t`New Message` });
export const SendMessage = command("conversation.send", { title: t`Send` });
export const MarkAsRead = command("conversation.markAsRead", { title: t`Mark as Read` });
export const MarkAsUnread = command("conversation.markAsUnread", { title: t`Mark as Unread` });
export const DeleteConversation = command("conversation.delete", { title: t`Delete Conversation…` });
export const MessagesHelp = command("help.messages", { title: t`Messages Help` });

const MESSAGES_COMMANDS = [
  ...STANDARD_COMMANDS, NewMessage, SendMessage, MarkAsRead, MarkAsUnread, DeleteConversation, BringAllToFront, MessagesHelp,
] as const;

/** Send has no key of the window's: Return is the message field's own, which runs it. */
export const MESSAGES_KEYMAP = defineShortcuts(MESSAGES_COMMANDS, {
  ...STANDARD_SHORTCUTS,
  "file.newMessage": "Mod+N",
  "conversation.send": "none",
  "conversation.markAsRead": "none",
  "conversation.markAsUnread": "none",
  "conversation.delete": "none",
  "window.bringAllToFront": "none",
  "help.messages": "none",
}, STANDARD_ALTERNATES);

// Close Window is the command, not the role: the role would close the real window, and nothing does
// here.
export const MESSAGES_MENUS: readonly MenuBarMenu[] = [
  { title: t`File`, items: [item(NewMessage), separator, item(CloseWindow)] },
  { title: t`Edit`, items: [role("undo"), role("redo"), separator, role("cut"), role("copy"), role("paste"), role("selectAll")] },
  {
    title: t`Conversation`, items: [
      item(SendMessage),
      separator,
      item(MarkAsRead),
      item(MarkAsUnread),
      separator,
      item(DeleteConversation, { isDestructive: true }),
    ],
  },
  { title: t`Window`, items: [role("minimize"), role("zoom"), separator, item(BringAllToFront)] },
  { title: t`Help`, items: [item(MessagesHelp)] },
];
