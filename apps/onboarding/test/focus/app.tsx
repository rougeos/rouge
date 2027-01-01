// The setup as the image starts it (src/main.tsx), over stand-ins for the services, for the keyboard
// walk in walk.py (T2999). SETUP_WALK=personal draws the part after the first sign-in instead.
import { render, ShellSurface, Fakes, fake, realOf } from "@rouge-kit/react";
import { computer } from "@rouge-kit/system";
import { fakeFirstAccount } from "@rouge-kit/system/first-account/testing";
import { startFakeCities, startFakeNetwork } from "@rouge-kit/system/testing";
import { computerDraft, installerSuggestions } from "../../src/computerAnswers.ts";
import { ComputerSetup } from "../../src/computerSetup.tsx";
import { PersonalSetup } from "../../src/personalSetup.tsx";
import { useComputerSetup } from "../../src/useComputerSetup.ts";
import { usePersonalDisplays } from "../../src/usePersonalDisplays.ts";
import { usePersonalSetup } from "../../src/usePersonalSetup.ts";
import { usePersonalStatus } from "../../src/usePersonalStatus.ts";
import { useSetupAppearance } from "../../src/useSetupAppearance.ts";

startFakeCities();
const { network } = await startFakeNetwork({
  seen: [{ name: { text: "Guest", bytes: "R3Vlc3Q=" }, security: "password", bars: 3 }],
});
// The sign-in stays at its last step, so that the panel that waits for it is there to be read.
const account = fakeFirstAccount({ create: ["key"], signin: ["showing"], delayMs: 300 });
const computerFakes = [fake(useComputerSetup, function useStandIn(settings) {
  const real = realOf(useComputerSetup)(settings);
  return { ...real, account: account.useFirstAccount() };
})];

const nothing = () => {};
const personalFakes = [
  fake(usePersonalDisplays, () => ({ displays: [process.env.SETUP_DISPLAY!], change: undefined, isShown: false })),
  fake(usePersonalStatus, () => ({ layout: "English (US)", battery: undefined, connection: undefined })),
  fake(useSetupAppearance, () => ({
    theme: "automatic" as const, wallpaper: "Sunset" as const, picture: undefined, accent: undefined, isMatching: false,
    isAvailable: true, isSaving: false, failure: undefined, failedChoice: undefined, canConfirm: true,
    onTheme: nothing, onWallpaper: nothing, onAccent: nothing, confirm: async () => true,
  })),
  fake(usePersonalSetup, () => ({
    isDue: true, person: { signInName: "sample", name: "Sample" }, keyboard: undefined, isFinishing: false,
    failure: undefined, finish: nothing,
  })),
];

if (process.env.SETUP_WALK === "personal") {
  render(
    <Fakes fakes={personalFakes}>
      <PersonalSetup accounts={undefined as never} service={undefined as never} directory={process.env.SETUP_WALLPAPERS!} />
    </Fakes>,
  );
} else {
  render(
    <Fakes fakes={computerFakes}>
      <ShellSurface name="setup" level="aboveAll" keyboard="whileShown">
        <ComputerSetup draft={computerDraft()} suggestions={installerSuggestions(undefined)} settings={computer} network={network} />
      </ShellSurface>
    </Fakes>,
  );
}
