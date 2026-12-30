// The person's setting, whether the apps that were open are opened again (T1806;
// docs/proposals/restoring-apps.md), told to the compositor: at the start and at each change. The
// compositor keeps what it was told, so where the file cannot be read nothing is said.
import { sayReopenSetting } from "@rouge-kit/shell-feed";
import { appReopening, current, watch } from "@rouge-kit/system";

export const tellReopening = (): void => {
  const say = () => {
    const read = current(appReopening.settings);
    if (read.kind === "value") {
      sayReopenSetting(read.value.isReopeningApps !== false);
    }
  };
  watch(appReopening.settings, say);
  say();
};
