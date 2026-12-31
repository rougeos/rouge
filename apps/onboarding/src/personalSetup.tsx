import { useEffect, useState, type FC } from "react";
import { Column } from "@rouge-kit/components";
import { batteryLevel, keyboard, network as cable, personArmsSpread, sun, wifi, wifiOff, wifiZero } from "@rouge-kit/icons";
import { t } from "@rouge-kit/intl";
import { LockBar, type LockBarItem } from "@rouge-kit/lock-look";
import { useIsMotionReduced } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import type { Accounts, AccountsService } from "@rouge-kit/system";
import { PersonalBackground } from "./personalBackground.tsx";
import { PersonalDisplays } from "./personalDisplays.tsx";
import { SetupAppearance } from "./setupAppearance.tsx";
import { SetupPanel } from "./setupPanel.tsx";
import { usePersonalSetup } from "./usePersonalSetup.ts";
import { usePersonalStatus } from "./usePersonalStatus.ts";
import { useSetupAppearance } from "./useSetupAppearance.ts";

//
// Props.
//

interface PersonalSetupProps {
  readonly accounts: Accounts;
  readonly service: Pick<AccountsService, "change">;
  readonly directory: string;
}

//
// Style.
//

const Center = tiwi(Column)`
  absolute
  inset-0
  items-center
  justify-center
`;

//
// Component.
//

export const PersonalSetup: FC<PersonalSetupProps> = props => {
  const { accounts, service, directory } = props;
  const choices = useSetupAppearance(directory);
  const setup = usePersonalSetup(accounts, service, choices);
  const { person, isDue, isFinishing, failure, finish } = setup;
  const { layout, battery, connection } = usePersonalStatus(setup.keyboard);
  const reduced = useIsMotionReduced();
  const [isLarge, setLarge] = useState(false);
  const [isStrong, setStrong] = useState(false);
  const [isStill, setStill] = useState(false);
  const [attempt, setAttempt] = useState(0);
  const isLeaving = isDue === false;
  const isDisabled = !isDue || !choices.isAvailable || choices.isSaving || isFinishing;
  const name = person?.name;
  // Unknown is also the first reading. Keep the gold and bar while the sources start.
  const [hasWaited, setWaited] = useState(false);
  useEffect(() => {
    const timer = setTimeout(() => setWaited(true), 1000);
    return () => clearTimeout(timer);
  }, []);
  const isReady = isDue !== undefined && choices.isAvailable;
  const notice = isLeaving ? undefined
    : isDue === undefined ? t`Waiting for your account.`
    : !choices.isAvailable && choices.failure === "unavailable" ? t`Appearance settings are unavailable.`
    : !choices.isAvailable ? t`Waiting for your appearance settings.`
    : choices.failedChoice === "wallpaper" ? t`Couldn’t save the wallpaper. Choose a picture again.`
    : choices.failedChoice === "theme" ? t`Couldn’t save the theme. Choose a theme again.`
    : choices.failedChoice === "accent" ? t`Couldn’t save the accent color. Choose again.`
    : !finish && !isDisabled ? t`This account can’t finish setup.`
    : failure || choices.failure ? t`Couldn’t finish setup. Check your choices and try again.`
    : undefined;
  const items: LockBarItem[] = [];
  if (battery?.isPresent && battery.percentage !== undefined) {
    const level = Math.round(battery.percentage);
    items.push({ kind: "status", label: t`Battery ${level}%`, testID: "setup-battery",
      icon: batteryLevel(level, battery.state === "charging"), text: t`${level}%` });
  }
  if (connection && connection.kind !== "noDevice") {
    const sign = connection.kind === "cable" ? { icon: cable, label: t`Ethernet connected` }
      : connection.kind === "wifi" ? { icon: wifi, label: t`Wi-Fi connected` }
      : connection.kind === "wifiOff" ? { icon: wifiOff, label: t`Wi-Fi off` }
      : { icon: wifiZero, label: t`Wi-Fi disconnected` };
    items.push({ kind: "status", testID: "setup-wifi", ...sign });
  }
  items.push({
    kind: "menu", label: t`Accessibility`, testID: "setup-access", trigger: personArmsSpread,
    entries: [
      { value: "large", label: t`Larger Text`, isChecked: isLarge },
      { value: "contrast", label: t`High Contrast`, isChecked: isStrong },
      { value: "motion", label: t`Reduce Motion`, isChecked: reduced || isStill, isDisabled: reduced },
    ],
    onAction: aid => {
      if (aid === "large") {
        setLarge(!isLarge);
      } else if (aid === "contrast") {
        setStrong(!isStrong);
      } else if (aid === "motion") {
        setStill(!isStill);
      }
    },
  });
  if (layout) {
    items.push({ kind: "status", label: t`Keyboard Layout · ${layout}`, testID: "setup-layout-menu", icon: keyboard, text: layout });
  }

  return (
    <PersonalDisplays isLeaving={isLeaving} isStill={reduced || isStill}
      background={(width, height) => (
        <PersonalBackground width={width} height={height} picture={choices.picture} attempt={attempt}
          isAvailable={choices.isAvailable} isStill={reduced || isStill} isStrong={isStrong} />
      )}>
      <Center role="none" appearance={choices.theme === "automatic" ? undefined : choices.theme}>
        {isReady || hasWaited ? (
          <SetupPanel page="personal" icon={person ?? sun} title={t`Make Rouge yours`}
            description={name ? t`Signed in as ${name}` : undefined}
            isLarge={isLarge} isStrong={isStrong} isBusy={isDisabled}
            notice={notice ? { title: notice, description: t`Press Command-Escape to use the desktop until you sign in again.` } : undefined}
            action={t`Go to Desktop`} onContinue={finish}>
            <SetupAppearance directory={directory} theme={choices.theme} wallpaper={choices.wallpaper}
              picture={choices.picture} isMatching={choices.isMatching} isDisabled={isDisabled} accent={choices.accent}
              onTheme={choices.onTheme} onWallpaper={wallpaper => {
                // The desktop can keep the same file after a failed preview. Try drawing it again.
                if (wallpaper === choices.wallpaper) {
                  setAttempt(n => n + 1);
                }
                choices.onWallpaper(wallpaper);
              }} onAccent={choices.onAccent} />
          </SetupPanel>
        ) : undefined}
        <LockBar label={t`System`} testID="setup-controls" inset={20} items={items} isResting={isLeaving} />
      </Center>
    </PersonalDisplays>
  );
};
