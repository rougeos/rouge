// Linux behaviour check (T2446). The test module routes password calls to check.py.
// Refuse to open the form if the module lacks those hooks or the stand-in is missing.
import { statSync } from "node:fs";
import { join } from "node:path";
import { fake, Fakes, log, realOf, render } from "@rouge-kit/react";
import { loadHost } from "@rouge-kit/react/platform";
import { accountsAt, accountsService, keyboard, networkAt, sound } from "@rouge-kit/system";
import { bluetoothAt } from "@rouge-kit/system/bluetooth";
import { Settings } from "../src/settings.tsx";
import { useChangePassword } from "../src/useChangePassword.ts";
import { openWindowState } from "../src/useSettingsWindow.ts";

const home = process.env.HOME;
const socket = process.env.KIT_TEST_PASSWORD_SOCKET;
if (!home || !socket || !statSync(socket).isSocket() || !("testSurface" in loadHost())) {
  throw new Error("This check requires the Linux test module and the disposable accounts fixture.");
}

// Record what Settings can serialize at each render, including between edits and
// while waiting for an answer. The controller, the controls and the call are real.
const observe = fake(useChangePassword, (...args) => {
  const state = realOf(useChangePassword)(...args);
  log("settings-password-state", state);
  return state;
});
const sleep = { interface: "com.rougeos.Sleep", socket: { path: join(home, "no-sleep-service") } };
render(
  <Fakes fakes={[observe]}>
    <Settings saved={await openWindowState()} output={sound.output} sleep={sleep}
      accounts={accountsAt(join(home, "accounts.json"))} accountsService={accountsService}
      network={networkAt({ file: join(home, "network.json"), socket: join(home, "network") })}
      bluetooth={bluetoothAt({ file: join(home, "bluetooth.json"), socket: join(home, "bluetooth") })}
      keyboardSettings={keyboard.settings} />
  </Fakes>,
);
