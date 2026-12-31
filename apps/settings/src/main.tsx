import { render } from "@rouge-kit/react";
import { accounts, accountsService, answersService, appReopening, keyboard, network, sound } from "@rouge-kit/system";
import { bluetooth } from "@rouge-kit/system/bluetooth";
import { Settings } from "./settings.tsx";
import { openWindowState } from "./useSettingsWindow.ts";

const sleep = { interface: "com.rougeos.Sleep", socket: { path: "/run/rouge-idle-guard/socket" } };

render(<Settings saved={await openWindowState()} output={sound.output} sleep={sleep}
  accounts={accounts} accountsService={accountsService} answersService={answersService} network={network} bluetooth={bluetooth}
  keyboardSettings={keyboard.settings} reopeningSettings={appReopening.settings} />);
