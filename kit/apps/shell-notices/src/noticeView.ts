// A notice as it is drawn: its row made into words, in the language of this moment, with its app's
// name and icon and what a press on it does.
import { plural, select, t, type Text } from "@rouge-kit/intl";
import type { AppIconFile } from "@rouge-kit/system";
import type { NoticeCardAction } from "./noticeCard.tsx";
import { CRITICAL, dataOf, type NoticeKind, type NoticeRow } from "./rules.ts";

//
// Types.
//

export interface NoticeView {
  readonly id: number;
  readonly kind: NoticeKind | "app";
  /** The app it is about or from; empty for the others of the desktop's own. */
  readonly app: string;
  /** When it came, in milliseconds since the epoch. */
  readonly posted: number;
  readonly appName: Text;
  readonly icon: AppIconFile | undefined;
  readonly title: Text;
  readonly body: Text;
  readonly time: Text;
  readonly actions: readonly NoticeCardAction[];
  readonly isCritical: boolean;
  readonly isUnread: boolean;
  /** Whether a press on the notice does something. */
  readonly isOpenable: boolean;
}

//
// Words.
//

/** The hour it came; where that was not today, the day's name, and past six days (a notice not yet
 *  seen stays) the date. No "now" or "5 minutes ago", which would need a clock that runs. */
function timeOf(posted: number, now: number): Text {
  const then = new Date(posted);
  if (now - posted >= 6 * 24 * 60 * 60_000) {
    const date = then.getDate();
    const month = select(`${then.getMonth()}`, { "0": "Jan", "1": "Feb", "2": "Mar", "3": "Apr", "4": "May", "5": "Jun", "6": "Jul", "7": "Aug", "8": "Sep", "9": "Oct", "10": "Nov", other: "Dec" });
    return t`${month} ${date}`;
  }
  if (then.toDateString() !== new Date(now).toDateString()) {
    return select(`${then.getDay()}`, { "0": "Sun", "1": "Mon", "2": "Tue", "3": "Wed", "4": "Thu", "5": "Fri", other: "Sat" });
  }
  const hour = then.getHours() % 12 || 12;
  const minute = `${then.getMinutes()}`.padStart(2, "0");
  const half = then.getHours() < 12 ? "am" : "pm";
  return t`${hour}:${minute} ${select(half, { am: "AM", other: "PM" })}`;
}

function words(row: NoticeRow, appName: string): Pick<NoticeView, "title" | "body"> {
  const { bytes = 0, percent } = dataOf(row);
  const isSmall = bytes < 1e9;
  const size = isSmall ? Math.round(bytes / 1e6) : Math.round(bytes / 1e8) / 10;
  const unit = select(isSmall ? "mb" : "gb", { mb: "MB", other: "GB" });
  switch (row.kind) {
    case null:
      return { title: row.title || appName, body: row.body ?? "" };
    case "appQuit":
      return { title: t`${appName} quit unexpectedly`, body: t`You can open it again.` };
    case "changesLost":
      return { title: t`Recent changes may be missing`, body: t`The computer lost power before everything was saved. Check your latest work.` };
    case "spaceLow":
      return { title: t`Disk space is low`, body: t`${size} ${unit} is left. Delete files you no longer need.` };
    case "spaceOut":
      return { title: t`The disk is almost full`, body: t`${size} ${unit} is left. Apps may not be able to save your work.` };
    case "battery":
      return {
        title: t`Battery is low`,
        body: percent === undefined ? t`Plug in the power adapter.` : t`${plural(percent, { other: "#" })}% is left. Plug in the power adapter.`,
      };
  }
}

export function noticeView(row: NoticeRow, names: ReadonlyMap<string, string>, icons: ReadonlyMap<string, AppIconFile>, now: number): NoticeView {
  const hasApp = row.app !== "";
  const name = names.get(row.app) || row.app;
  return {
    id: row.id,
    kind: row.kind ?? "app",
    app: row.app,
    posted: row.posted,
    appName: hasApp ? name : t`System`,
    icon: icons.get(row.app),
    ...words(row, name),
    time: timeOf(row.posted, now),
    actions: row.kind === "appQuit" ? [{ id: "open", label: t`Open Again` }] : [],
    isCritical: CRITICAL.has(row.kind),
    isUnread: row.isSeen === 0,
    isOpenable: hasApp,
  };
}
