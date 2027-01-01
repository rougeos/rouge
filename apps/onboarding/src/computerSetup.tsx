import { useCallback, useEffect, useLayoutEffect, useRef, useState, useSyncExternalStore, type FC } from "react";
import { Column } from "@rouge-kit/components";
import { batteryLevel, keyboard, network as cable, personArmsSpread, sun, wifi, wifiOff, wifiZero } from "@rouge-kit/icons";
import { setLanguage, t } from "@rouge-kit/intl";
import { GoldBackground, LockBar, type LockBarItem } from "@rouge-kit/lock-look";
import { mayConfirm, useIsMotionReduced, useViewSize, type HostNode } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { layoutName, type computer, type Network } from "@rouge-kit/system";
import {
  computerLanguage, computerPage, languageDraft, listedKeyboard, zoneChoice,
  type computerDraft, type ComputerAnswers, type ComputerPage, type InstallerSuggestions,
} from "./computerAnswers.ts";
import { SetupAccount, type AccountNames } from "./setupAccount.tsx";
import { SetupRecovery } from "./setupRecovery.tsx";
import { SetupLanguage } from "./setupLanguage.tsx";
import { SetupNetwork } from "./setupNetwork.tsx";
import { SetupPanel } from "./setupPanel.tsx";
import { SetupPrivacy } from "./setupPrivacy.tsx";
import { SetupZone } from "./setupZone.tsx";
import { confirmPrivacy, privacyDraft } from "./privacyAnswers.ts";
import { useComputerSetup } from "./useComputerSetup.ts";

//
// Props.
//

interface ComputerSetupProps {
  readonly draft: ReturnType<typeof computerDraft>;
  readonly suggestions: InstallerSuggestions;
  readonly settings: typeof computer | undefined;
  readonly network: Network | undefined;
  readonly isFrozen?: boolean;
}

//
// Style.
//

const Screen = tiwi(Column)`
  size-full
  overflow-hidden
  bg-black
`;

const Center = tiwi(Column)`
  absolute
  inset-0
  items-center
  justify-center
`;

//
// Component.
//

export const ComputerSetup: FC<ComputerSetupProps> = props => {
  const { draft, suggestions, settings, network, isFrozen } = props;
  const { account, reading, layouts, battery, connection, isSaving, failure, save } = useComputerSetup(settings);
  const isNew = account.kind === "ready";
  const screen = useRef<HostNode>(null);
  const size = useViewSize(screen);
  const reduced = useIsMotionReduced();
  const [isLarge, setLarge] = useState(suggestions.isLarge ?? false);
  const [isStrong, setStrong] = useState(suggestions.isStrong ?? false);
  const [isStill, setStill] = useState(suggestions.isStill ?? false);
  const [privacy, setPrivacy] = useState(() => privacyDraft());
  const [names, setNames] = useState<AccountNames>({ full: "" });
  const confirmedPrivacy = confirmPrivacy(privacy);
  const { page, edits, zone } = useSyncExternalStore(draft.subscribe, draft.read);
  // Kit matches the full locale to a catalog. Only this program changes language.
  // The canvas shares a process with other screens and supplies no settings.
  const language = computerLanguage(reading, suggestions, edits);
  const requestedLanguage = useRef<string>(undefined);
  const showLanguage = useCallback((locale: string | undefined) => {
    if (settings && isNew && locale && requestedLanguage.current !== locale) {
      requestedLanguage.current = locale;
      setLanguage(locale);
    }
  }, [settings, isNew]);
  useLayoutEffect(() => showLanguage(language), [language, showLanguage]);
  const change = (edit: Partial<ComputerAnswers>) => {
    showLanguage(edit.language);
    draft.keep({ page: "language", zone, edits: { ...draft.read().edits, ...edit } });
  };

  const value = languageDraft(reading, layouts, suggestions, edits);
  const canUse = value !== undefined && listedKeyboard(layouts, value.keyboard);
  const current = computerPage(reading, canUse ? value : undefined, page, zone?.zone);
  const hasChanged = !!page && page !== "language" && current === "language";
  // Keep the restored choices once. Later changes must be compared with it, even
  // when both newly reported settings look like complete answers.
  useEffect(() => {
    if (isNew && !page && (current === "privacy" || current === "network") && value && reading.timeZone) {
      const saved = current === "privacy" && reading.timeZone.inForce;
      draft.keep({ edits: value, page: current, zone: saved ? zoneChoice(saved) : undefined });
    }
  }, [current, draft, isNew, page, reading.timeZone, value]);
  const setPage = (next: ComputerPage) => draft.keep({ page: next, edits, zone });
  const confirm = async (answers: ComputerAnswers) => {
    const saving = save(answers);
    if (!saving) {
      return;
    }
    // While the two writes run, even a fully matching reading cannot navigate.
    const pending = { edits: answers, zone, page: "language" } as const;
    draft.keep(pending);
    if (await saving && draft.read() === pending) {
      draft.keep({ edits: answers, zone, page: "network" });
    }
  };

  // Even an undo before the key page was painted requires fresh password fields.
  const before = account.kind === "ready" ? account.before : undefined;
  const [undo, setUndo] = useState({ before, generation: 0 });
  if (before?.kind === "undone" && before !== undo.before) {
    setUndo({ before, generation: undo.generation + 1 });
  }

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
  const active = reading.keyboard?.inForce;
  const layout = active && layoutName(layouts, active);
  if (layout) {
    items.push({ kind: "status", label: t`Keyboard Layout · ${layout}`, testID: "setup-layout-menu", icon: keyboard, text: layout });
  }

  return (
    <Screen ref={screen} role="none">
      {size ? (
        <GoldBackground w={size.width} h={size.height} color="#f0b100" speed={1} density="medium"
          isFrozen={isFrozen} isHeld={reduced || isStill} isSharedClock light="shafts" cornerRadius={16}
          veil={isStrong ? 0.65 : 0.2} />
      ) : undefined}
      <Center role="none">
        {account.kind === "notKnown" ? (
          <SetupPanel page="retry" icon={sun} title={t`Can’t check this computer`}
            description={account.isKeyConfirmed ? t`Keep your recovery key. Setup needs to check whether the account was created.`
              : t`Setup needs to check whether this computer already has an account.`}
            isLarge={isLarge} isStrong={isStrong} action={t`Try Again`} onContinue={() => {
              if (mayConfirm()) {
                account.askAgain();
              }
            }} />
        ) : account.kind === "key" ? (
          <SetupRecovery account={account} isLarge={isLarge} isStrong={isStrong} />
        ) : account.kind === "confirming" || account.kind === "signingIn" ? (
          <SetupPanel key={account.kind} page={account.kind === "confirming" ? "confirming" : "signing-in"}
            icon={sun} title={account.kind === "confirming" ? t`Checking Account…` : t`Signing In…`}
            description={account.isSlow ? t`This is taking longer than usual.` : undefined}
            isLarge={isLarge} isStrong={isStrong} hidesActions />
        ) : account.kind === "asking" || account.kind === "over" ? undefined : account.kind === "making" || current === "account" ? (
          <SetupAccount key={undo.generation} settings={settings} account={account} answers={value}
            zone={zone?.zone} privacy={confirmedPrivacy} isLarge={isLarge} isStrong={isStrong}
            names={names} onChange={setNames} onBack={() => setPage("privacy")} />
        ) : current === "network" ? (
          <SetupNetwork isLarge={isLarge} isStrong={isStrong} network={network} onBack={() => setPage("language")}
            onContinue={() => setPage("zone")} />
        ) : current === "zone" ? (
          <SetupZone settings={settings} suggestion={suggestions.timeZone} choice={zone}
            isLarge={isLarge} isStrong={isStrong} onBack={() => setPage("network")}
            onChange={choice => draft.keep({ edits, zone: choice, page: "zone" })}
            onSaved={choice => draft.keep({ edits, zone: choice, page: "privacy" })} />
        ) : current === "privacy" ? (
          <SetupPrivacy value={privacy} isLarge={isLarge} isStrong={isStrong} onChange={setPrivacy}
            onBack={() => setPage("zone")} onContinue={settings && confirmedPrivacy ? () => {
              if (mayConfirm()) {
                setPage("account");
              }
            } : undefined} />
        ) : current === "language" ? (
          <SetupLanguage value={value} layouts={layouts} isLarge={isLarge} isStrong={isStrong} isSaving={isSaving}
            failure={hasChanged && !failure ? "unknown" : failure}
            onChange={change}
            onBack={() => setPage("welcome")} onSave={canUse ? confirm : undefined} />
        ) : (
          <SetupPanel page="welcome" icon={sun} title={t`Welcome to Rouge`}
            description={t`Set up this computer, online or offline.`}
            isLarge={isLarge} isStrong={isStrong} action={t`Get Started`} onContinue={() => setPage("language")} />
        )}
      </Center>
      <LockBar label={t`System`} testID="setup-controls" inset={20} items={items} />
    </Screen>
  );
};
