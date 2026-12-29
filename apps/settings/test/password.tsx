// Linux behaviour check (T2446). The test module routes password calls to check.py.
// Refuse to open the form if the module lacks those hooks or the stand-in is missing.
import { statSync, watch } from "node:fs";
import { join } from "node:path";
import { useState } from "react";
import { fake, Fakes, log, realOf, render } from "@rouge-kit/react";
import { loadHost } from "@rouge-kit/react/platform";
import { accountsAt, accountsService, keyboard, networkAt, sound } from "@rouge-kit/system";
import { bluetoothAt } from "@rouge-kit/system/bluetooth";
import { Settings } from "../src/settings.tsx";
import { useChangePassword } from "../src/useChangePassword.ts";
import { useIdentityChecks } from "../src/useIdentityChecks.ts";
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

// Never read installed apps or write an answer. The test releases the reply
// after inspecting the controls while the change is still in flight.
const reply = join(home, "identity-reply");
const identity = fake(useIdentityChecks, () => {
  const [rows, setRows] = useState<ReturnType<typeof useIdentityChecks>["rows"]>([
    { id: "org.example.Browser", name: "Browser", state: "yes" },
    { id: "org.example.Calendar", name: "Calendar", state: "no" },
    { id: "org.example.Files", name: "Files", state: "pending" },
    { id: "org.example.Mail", name: "Mail", state: "unanswered" },
    { id: "org.example.Notes", name: "Notes", state: "unavailable" },
  ]);
  const [saving, setSaving] = useState<string>();
  return {
    status: "ready", rows, saving, problem: undefined, refresh: () => {},
    set: (id, isAllowed) => {
      const watcher = watch(reply, () => {
        watcher.close();
        setRows(current => current.map(row => row.id === id ? { ...row, state: isAllowed ? "yes" : "no" } : row));
        setSaving(undefined);
      });
      setSaving(id);
    },
  };
});
const answersService = { save: async () => { throw new Error("Unexpected permission write in Settings test"); } };
const sleep = { interface: "com.rougeos.Sleep", socket: { path: join(home, "no-sleep-service") } };
render(
  <Fakes fakes={[observe, identity]}>
    <Settings saved={await openWindowState()} output={sound.output} sleep={sleep}
      accounts={accountsAt(join(home, "accounts.json"))} accountsService={accountsService}
      answersService={answersService}
      network={networkAt({ file: join(home, "network.json"), socket: join(home, "network") })}
      bluetooth={bluetoothAt({ file: join(home, "bluetooth.json"), socket: join(home, "bluetooth") })}
      keyboardSettings={keyboard.settings} />
  </Fakes>,
);
