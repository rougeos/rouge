// How far a download is. Only what the service says: the total is of the parts known so far, so it
// can grow, and there is none until the service gives one.
import { formatSize, t } from "@rouge-kit/intl";

export function downloadedSize(received: number | undefined, total: number | undefined) {
  if (received === undefined) {
    return undefined;
  }
  const done = formatSize(received);
  if (total === undefined) {
    return t`${done} downloaded`;
  }
  const size = formatSize(total);
  return t`${done} of about ${size}`;
}
