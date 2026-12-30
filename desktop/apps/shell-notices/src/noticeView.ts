// A notice as it is drawn: its row made into words, in the language of this moment, with its app's
// name and icon and what a press on it does.
import { formatDate, formatTime, plural, select, t, type Text } from "@rouge-kit/intl";
import type { AppIconFile } from "@rouge-kit/system";
import { DiskText, diskName } from "@rouge-kit/system/disks";
import type { NoticeCardAction } from "./noticeCard.tsx";
import { CRITICAL, dataOf, PRESSING, type NoticeData, type NoticeKind, type NoticeRow } from "./rules.ts";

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
  /** Its banner stays until it is answered. */
  readonly isStaying: boolean;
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
    return formatDate(then, { month: "short", day: "numeric" });
  }
  if (then.toDateString() !== new Date(now).toDateString()) {
    return formatDate(then, { weekday: "short" });
  }
  return formatTime(then);
}

function diskWords({ disk: told, what, isReopened }: NoticeData): Pick<NoticeView, "title" | "body"> {
  const { name, kind = "disk", size = 0, number = 1 } = told ?? {};
  const disk = diskName({ name: name === undefined ? undefined : new DiskText(name, true), kind, size, number });
  const missing = t`The latest changes may be missing.`;
  switch (what) {
    case "failed":
      return { title: t`Couldn’t eject “${disk}”`, body: t`Not everything may have been written to it. Check your latest changes.` };
    case "slept":
      return {
        title: t`Couldn’t eject “${disk}” after sleep`,
        body: isReopened ? missing : t`Changes may be missing. If it is still connected, open it and eject it again.`,
      };
    case "fault":
      return { title: t`Couldn’t write to “${disk}”`, body: t`The drive reported a problem. The latest changes may be missing.` };
    default:
      return { title: t`“${disk}” was disconnected`, body: missing };
  }
}

/** When the computer turns itself off, and what to do. */
function batteryWords({ percent, minutes, offPercent }: NoticeData, isNearlyEmpty: boolean): Pick<NoticeView, "title" | "body"> {
  const title = isNearlyEmpty ? t`Battery is almost empty` : t`Battery is low`;
  // Before the base's service is read, only the charge is known.
  if (offPercent === undefined) {
    return { title, body: percent === undefined ? t`Plug in the power adapter.` : t`${plural(percent, { other: "#" })}% is left. Plug in the power adapter.` };
  }
  if (minutes !== undefined) {
    const until = Math.max(minutes, 1);
    return {
      title,
      body: isNearlyEmpty
        ? t`${plural(until, { one: "Connect the charger now. The computer turns off in about a minute.", other: "Connect the charger now. The computer turns off in about # minutes." })}`
        : t`${plural(until, { one: "Connect the charger. The computer turns off in about a minute.", other: "Connect the charger. The computer turns off in about # minutes." })}`,
    };
  }
  if (percent !== undefined) {
    return {
      title,
      body: isNearlyEmpty
        ? t`Connect the charger now. ${percent}% is left, and the computer turns off at ${offPercent}%.`
        : t`Connect the charger. ${percent}% is left, and the computer turns off at ${offPercent}%.`,
    };
  }
  return {
    title,
    body: isNearlyEmpty
      ? t`Connect the charger now. The computer turns off at ${offPercent}%.`
      : t`Connect the charger. The computer turns off at ${offPercent}%.`,
  };
}

function words(row: NoticeRow, appName: string): Pick<NoticeView, "title" | "body"> {
  const { bytes = 0, network: name = "", apps: count = 0, gone = 0 } = dataOf(row);
  const isSmall = bytes < 1e9;
  const size = isSmall ? Math.round(bytes / 1e6) : Math.round(bytes / 1e8) / 10;
  const unit = isSmall ? t({ note: "Megabytes, after a number" })`MB` : t({ note: "Gigabytes, after a number" })`GB`;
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
    case "appsLeft": {
      const total = count + gone;
      const stillHere = count === 1 ? t`1 of the ${total} apps that were open is still here.` : t`${count} of the ${total} apps that were open are still here.`;
      return {
        title: t`${plural(count, { one: "Open your app again?", other: "Open your apps again?" })}`,
        body: gone > 0 ? stillHere : t`${plural(count, { one: "# app was open last time.", other: "# apps were open last time." })}`,
      };
    }
    case "disk":
      return diskWords(dataOf(row));
    case "joinFailed":
      return { title: t`Couldn’t Join ${name}`, body: "" };
    case "battery":
    case "batteryOut":
      return batteryWords(dataOf(row), row.kind === "batteryOut");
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
    actions:
      row.kind === "appQuit" ? [{ id: "open", label: t`Open Again` }]
      : row.kind === "appsLeft" ? [{ id: "open", label: t`Open` }, { id: "dismiss", label: t`Not Now` }]
      : [],
    isCritical: CRITICAL.has(row.kind),
    isStaying: PRESSING.has(row.kind),
    isUnread: row.isSeen === 0,
    isOpenable: hasApp,
  };
}
