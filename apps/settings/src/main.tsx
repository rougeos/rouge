import { render } from "@rouge-kit/react";
import { accounts, accountsService, sound } from "@rouge-kit/system";
import { Settings } from "./settings.tsx";
import { openWindowState } from "./useSettingsWindow.ts";

const sleep = { interface: "com.rougeos.Sleep", socket: { path: "/run/rouge-idle-guard/socket" } };

render(<Settings saved={await openWindowState()} output={sound.output} sleep={sleep}
  accounts={accounts} accountsService={accountsService} />);
