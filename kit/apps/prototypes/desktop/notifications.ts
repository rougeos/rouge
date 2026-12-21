// The notices of the notification prototype (T203): what a notification holds, and the made-up
// ones the canvas posts and lays side by side. Every name, message and time is invented; the
// clock of the fixture reads Thursday, January 15, 4:40 PM.
import type { Icon as IconData } from "@rouge-kit/icons";
import { batteryLow, calendar, download, image, mail, messageCircle, refreshCw } from "@rouge-kit/icons";

/** Who sent it: an app, or the desktop itself (`system`, whose notices alone may be critical). */
export type NoticeSource = "messages" | "calendar" | "files" | "photos" | "mail" | "system";

/** A button of a notice: an id the app is told, and its label. At most three, as Windows and
 *  the freedesktop servers commonly show (macOS: up to four, behind a menu when more than two). */
export interface NoticeAction {
  readonly id: string;
  readonly label: string;
}

export interface Notice {
  readonly id: string;
  readonly source: NoticeSource;
  readonly title: string;
  readonly body: string;
  /** As the card shows it ("now", "9:30 AM"). */
  readonly time: string;
  readonly actions: readonly NoticeAction[];
  /** A message's sender, when the notice can be answered in place (its Reply action). */
  readonly replyTo?: string;
  /** A picture sent with it (drawn as one of the Materials posters: there is no image element). */
  readonly pictureSeed?: number;
  /** Critical: only the desktop's own notices (battery, disk full); an app's request for it is
   *  taken as normal. It is announced at once, stays until answered, and shows through Do Not
   *  Disturb. */
  readonly isCritical?: boolean;
  /** Not yet seen: it arrived while the column was closed (T225's column marks it). */
  readonly isUnread?: boolean;
}

/** How each source is drawn: its name, its tile's color and its icon. */
export const SOURCES: Record<NoticeSource, { readonly name: string; readonly color: string; readonly icon: IconData }> = {
  messages: { name: "Messages", color: "#3faa5a", icon: messageCircle },
  calendar: { name: "Calendar", color: "#e0772e", icon: calendar },
  files: { name: "Files", color: "#3b82c4", icon: download },
  photos: { name: "Photos", color: "#8a5cc9", icon: image },
  mail: { name: "Mail", color: "#2f6fd0", icon: mail },
  system: { name: "System", color: "#6b7280", icon: refreshCw },
};

/** The icon of a critical system notice, in place of the source's. */
export const CRITICAL_ICON = batteryLow;

/** The notices the knobs post and the cases show, by kind. */
export const NOTICES = {
  message: {
    id: "message",
    source: "messages",
    title: "Ana Lima",
    body: "Are we still on for the review at five? I can move it if you need.",
    time: "now",
    actions: [{ id: "reply", label: "Reply" }, { id: "read", label: "Mark as Read" }],
    replyTo: "Ana Lima",
  },
  event: {
    id: "event",
    source: "calendar",
    title: "Design review",
    body: "5:00 PM to 5:45 PM, Room 4. Starts in 15 minutes.",
    time: "4:45 PM",
    actions: [{ id: "snooze", label: "Snooze" }, { id: "join", label: "Join" }],
  },
  download: {
    id: "download",
    source: "files",
    title: "Download finished",
    body: "site-photos-2025.zip (412 MB) is in Downloads.",
    time: "now",
    actions: [{ id: "show", label: "Show in Files" }],
  },
  update: {
    id: "update",
    source: "system",
    title: "Update ready",
    body: "Restart to finish installing the update. Your windows will reopen.",
    time: "now",
    actions: [{ id: "restart", label: "Restart" }, { id: "later", label: "Tonight" }],
  },
  battery: {
    id: "battery",
    source: "system",
    title: "Battery low",
    body: "5% left, about 10 minutes. Plug in to keep working.",
    time: "now",
    actions: [{ id: "saver", label: "Turn On Battery Saver" }],
    isCritical: true,
  },
  picture: {
    id: "picture",
    source: "photos",
    title: "Shared album updated",
    body: "Jonas added 12 photos to Lake weekend.",
    time: "now",
    actions: [],
    pictureSeed: 3,
  },
  long: {
    id: "long",
    source: "mail",
    title: "Re: Quarterly planning, budget follow-ups and the revised schedule for the spring launch",
    body: "Thanks for sending the draft over so quickly. I went through every section and left comments on the budget table, the hiring plan and the two open risks; the schedule looks right to me apart from the second milestone, which I think needs another week because the vendor has not confirmed the delivery date yet. Can we talk it through tomorrow morning before the wider meeting?",
    time: "4:12 PM",
    actions: [{ id: "reply", label: "Reply" }, { id: "archive", label: "Archive" }],
  },
  burst1: {
    id: "burst1",
    source: "messages",
    title: "Team chat",
    body: "Sam: the build is green again.",
    time: "now",
    actions: [{ id: "reply", label: "Reply" }],
    replyTo: "Team chat",
  },
  burst2: {
    id: "burst2",
    source: "messages",
    title: "Team chat",
    body: "Priya: nice, merging mine now.",
    time: "now",
    actions: [{ id: "reply", label: "Reply" }],
    replyTo: "Team chat",
  },
  burst3: {
    id: "burst3",
    source: "messages",
    title: "Team chat",
    body: "Sam: who has the notes from Tuesday?",
    time: "now",
    actions: [{ id: "reply", label: "Reply" }],
    replyTo: "Team chat",
  },
} satisfies Record<string, Notice>;

export type NoticeKind = keyof typeof NOTICES;

/** The center's notices at the start of the live entry, newest first: a few from three apps. */
export const IN_CENTER: readonly Notice[] = [
  { ...NOTICES.event, isUnread: true },
  { ...NOTICES.burst2, id: "c-b2", time: "4:31 PM", isUnread: true },
  { ...NOTICES.burst1, id: "c-b1", time: "4:30 PM" },
  { ...NOTICES.long, id: "c-long" },
  { ...NOTICES.download, id: "c-download", time: "3:58 PM" },
  { ...NOTICES.message, id: "c-message", time: "2:05 PM", body: "Sent you the slides." },
];

/** Many notices, for a center that scrolls. */
export const MANY: readonly Notice[] = [
  ...IN_CENTER,
  { ...NOTICES.picture, id: "m-picture", time: "1:40 PM" },
  { ...NOTICES.update, id: "m-update", time: "12:02 PM" },
  { ...NOTICES.event, id: "m-event", title: "Lunch with Kai", body: "12:30 PM, Café on Main.", time: "12:15 PM" },
  { ...NOTICES.download, id: "m-download", body: "invoice-0114.pdf (220 KB) is in Downloads.", time: "11:20 AM" },
  { ...NOTICES.burst3, id: "m-b3", time: "10:02 AM" },
  { ...NOTICES.long, id: "m-long", title: "Weekly digest", body: "Five threads you follow have new replies.", time: "9:30 AM" },
];

/** Notices grouped by their source, the groups in the order of their newest notice. */
export function bySource(notices: readonly Notice[]): { readonly source: NoticeSource; readonly notices: readonly Notice[] }[] {
  const groups: { source: NoticeSource; notices: Notice[] }[] = [];
  for (const n of notices) {
    const g = groups.find(x => x.source === n.source);
    if (g) g.notices.push(n);
    else groups.push({ source: n.source, notices: [n] });
  }
  return groups;
}
