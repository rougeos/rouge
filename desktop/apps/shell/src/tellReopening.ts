// The person's setting, whether the apps that were open are opened again (T1806;
// docs/proposals/restoring-apps.md), told to the compositor wherever it has another: as it first says
// its own, and at each change of the file. The compositor keeps what it was told, so where the file
// cannot be read nothing is said.
import { sayReopenSetting, watchReopening } from "@rouge-kit/shell-feed";
import { appReopening, current, watch } from "@rouge-kit/system";

export const tellReopening = (): void => {
  let told: boolean | undefined;
  const say = () => {
    const read = current(appReopening.settings);
    if (read.kind !== "value" || told === undefined) {
      return;
    }
    const isOn = read.value.isReopeningApps !== false;
    if (isOn !== told) {
      sayReopenSetting(isOn);
    }
  };
  watch(appReopening.settings, say);
  told = watchReopening(isOn => {
    told = isOn;
    say();
  }).now;
  say();
};
