import { fileURLToPath } from "node:url";
import { log, render } from "@rouge-kit/react";
import { accounts, accountsService, answersService, appearance, appReopening, keyboard, network, sound, wallpaper } from "@rouge-kit/system";
import { bluetooth } from "@rouge-kit/system/bluetooth";
import { developmentEnvironmentsService, environmentLinksService } from "@rouge-kit/system/environments";
import { Settings } from "./settings.tsx";
import { canStartSettings, waitForAccount } from "./useAccount.ts";
import { openWindowState } from "./useSettingsWindow.ts";

const sleep = { interface: "com.rougeos.Sleep", socket: { path: "/run/rouge-idle-guard/socket" } };

// Beside this app in the image and in a checkout: first-start setup brings them (apps/onboarding).
const wallpaperFolder = fileURLToPath(new URL("../../onboarding/wallpapers", import.meta.url));

const desktop = process.env.XDG_CURRENT_DESKTOP;
const [saved, releaseStartupWatch] = await Promise.all([openWindowState(), waitForAccount(accounts, desktop)]);
if (!releaseStartupWatch || !canStartSettings(accounts, desktop)) {
  releaseStartupWatch?.();
  saved?.db.raw.close();
  log("Settings could not read the signed-in account.");
  process.exit(1);
}

render(<Settings saved={saved} output={sound.output} sleep={sleep}
  accounts={accounts} accountsService={accountsService} answersService={answersService} network={network} bluetooth={bluetooth}
  environmentsService={developmentEnvironmentsService} linksService={environmentLinksService}
  keyboardSettings={keyboard.settings} reopeningSettings={appReopening.settings}
  appearanceSettings={appearance.settings} wallpaperSettings={wallpaper.settings} wallpaperFolder={wallpaperFolder}
  localesFolder="/usr/lib/locale" session={process.env} releaseStartupWatch={releaseStartupWatch} />);
