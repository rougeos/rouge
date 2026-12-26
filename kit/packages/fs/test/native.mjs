// Whether the checks of an operation can run: they need the native module (KIT_ADDON, or the
// workspace's build). Without one, or with one built before the operation existed, they are skipped
// with the reason; where CI is set, as in the workflow, they fail instead, so that a green run
// there means they ran.
import { loadHost } from "@rouge-kit/react/platform";

export function needsNative(operation) {
  let reason;
  try {
    reason = loadHost()[operation] ? undefined : "the native module is older than the operation";
  } catch (error) {
    reason = `no native module: ${error.message}`;
  }
  return { reason, skip: process.env.CI ? false : (reason ?? false) };
}
