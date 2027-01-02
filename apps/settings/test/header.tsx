// The shipped window with one made-up environment, for header.py (T3013). Nothing here reads or
// changes an account, an environment or an app.
import { join } from "node:path";
import { fake, Fakes, render } from "@rouge-kit/react";
import { accountsAt, accountsService, appReopening, keyboard, networkAt, sound, appearance, wallpaper } from "@rouge-kit/system";
import { bluetoothAt } from "@rouge-kit/system/bluetooth";
import { Settings } from "../src/settings.tsx";
import { useAccount } from "../src/useAccount.ts";
import { useEnvironmentFolders } from "../src/useEnvironmentFolders.ts";
import { useEnvironmentLinks } from "../src/useEnvironmentLinks.ts";
import { useEnvironments } from "../src/useEnvironments.ts";
import { useProjectsFolder } from "../src/useProjectsFolder.ts";
import { openWindowState } from "../src/useSettingsWindow.ts";

const home = process.env.HOME;
if (!home) {
  throw new Error("This check requires a disposable home folder.");
}

const done = async () => undefined;
const account = fake(useAccount, () => ({
  isAdministrator: true, hasDevMode: true, isChecking: false, initials: "AL", onRetry: () => {},
}));
const environments = fake(useEnvironments, () => ({
  status: "ready", imagesStatus: "ready", isSaving: false, problem: undefined, refusedFolder: undefined,
  restartNeeded: [], images: [{ id: "full", image: "example/full:1", name: "Full 1", isDefault: true }],
  pastImages: [],
  environments: [{
    id: "tools", name: "Tools", color: "blue", image: "example/full:1", folders: [], state: "stopped",
    sessions: [], ended: [], setup: { kind: "ready" },
  }],
  create: done, rename: async () => false, setColor: () => {}, setFolders: () => {},
  refresh: () => {}, clearProblem: () => {},
}));
const links = fake(useEnvironmentLinks, () => ({
  status: "loading", apps: [], environments: [], saving: undefined, problem: undefined, refusal: undefined,
  changeLink: async () => {}, refresh: () => {},
}));
const projects = fake(useProjectsFolder, () => ({ isPending: false, path: join(home, "Projects") }));
const folders = fake(useEnvironmentFolders, () => ({
  home, places: [], canChoose: false, isChoosing: false, problem: undefined, choose: () => {},
}));

const unexpected = async () => { throw new Error("Unexpected change in the Settings header check"); };
render(
  <Fakes fakes={[account, environments, links, projects, folders]}>
    <Settings saved={await openWindowState()} output={sound.output}
      sleep={{ interface: "com.rougeos.Sleep", socket: { path: join(home, "no-sleep-service") } }}
      accounts={accountsAt(join(home, "accounts.json"))} accountsService={accountsService}
      answersService={{ save: unexpected }}
      environmentsService={{ create: unexpected, rename: unexpected, setColor: unexpected, setFolders: unexpected }}
      linksService={{ link: unexpected, unlink: unexpected }}
      network={networkAt({ file: join(home, "network.json"), socket: join(home, "network") })}
      bluetooth={bluetoothAt({ file: join(home, "bluetooth.json"), socket: join(home, "bluetooth") })}
      keyboardSettings={keyboard.settings} reopeningSettings={appReopening.settings}
      appearanceSettings={appearance.settings} wallpaperSettings={wallpaper.settings}
      wallpaperFolder={join(home, "wallpapers")} localesFolder="/usr/lib/locale" session={process.env} />
  </Fakes>,
);
