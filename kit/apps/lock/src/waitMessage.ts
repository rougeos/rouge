// How long it is until the next password can be tried, in words.
import { plural, t, type Text } from "@rouge-kit/intl";

/** `seconds`: 1 or more, as `useWait` counts them. */
export function waitMessage(seconds: number): Text {
  if (seconds <= 60) {
    return t`Too many attempts. Try again in ${plural(seconds, { one: "# second", other: "# seconds" })}.`;
  }
  const all = Math.ceil(seconds / 60);
  const hours = Math.floor(all / 60);
  const minutes = all % 60;
  if (hours === 0) {
    return t`Too many attempts. Try again in ${plural(minutes, { one: "# minute", other: "# minutes" })}.`;
  }
  return minutes === 0
    ? t`Too many attempts. Try again in ${plural(hours, { one: "# hour", other: "# hours" })}.`
    : t`Too many attempts. Try again in ${plural(hours, { one: "# hour", other: "# hours" })} ${plural(minutes, { one: "# minute", other: "# minutes" })}.`;
}
