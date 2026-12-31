// The settings that are more than a value: lists (networks, devices, accounts, apps, the kinds
// of access), the states the system reports (backup, update, battery, disk), the pictures
// (light or dark, the wallpaper, the display's size) and the cards (you, this computer). Each
// reads what it shows from the system's controller and its value from the window's.
import { useState, type FC } from "react";
import { tiwi } from "@rouge-kit/style";
import { appWindow, camera, folderOpen, headphones, keyboard as keyboardIcon, mapPin, mic, printer, screenShare, speaker, wifi, wifiHigh, wifiLow, wifiZero, laptop } from "@rouge-kit/icons";
import { Button, Column, Dialog, SectionRow, SectionRows, Select } from "@rouge-kit/components";
import type { Hue, Setting } from "./catalog.ts";
import type { SettingValue } from "./useSettingValues.ts";
import { accentOf, batteryLine, isDarkIn } from "./shown.ts";
import { useBatteryStatus } from "./useBatteryStatus.ts";
import { useSystem } from "./useSystem.ts";
import { accountsGlyph, backupGlyph, updateGlyph } from "./glyphs.ts";
import { AccentChooser } from "./accentChooser.tsx";
import { AgentAccountRows } from "./agentAccountRows.tsx";
import { AreaTile } from "./areaTile.tsx";
import { BatteryBar } from "./batteryBar.tsx";
import { BatteryHealth } from "./batteryHealth.tsx";
import { BatteryHistory } from "./batteryHistory.tsx";
import { BatteryUsage } from "./batteryUsage.tsx";
import { ItemRows } from "./itemRows.tsx";
import { ModeChooser } from "./modeChooser.tsx";
import { PersonDisc } from "./personDisc.tsx";
import { StartOverRow } from "./startOverRow.tsx";
import { StatusPanel } from "./statusPanel.tsx";
import { StorageBar } from "./storageBar.tsx";
import { WallpaperPreviews } from "./wallpaperPreviews.tsx";
import { FIRST_WALLPAPER } from "./wallpapers.ts";
import { strings } from "./strings.ts";

//
// Props.
//

interface CustomSettingProps {
  readonly setting: Setting;
  readonly values: ReadonlyMap<string, SettingValue>;
  readonly isMarked: boolean;
  readonly testID: string;
  readonly onChange: (id: string, value: SettingValue) => void;
  readonly onOpenApp: (id: string) => void;
}

//
// Style.
//

// The two parts of a section that are no rows (the charts, the storage bar) draw what a row draws
// by itself: the panel's inset, and the mark of a search result.
const Part = tiwi(Column)`
  w-full
  corner-continuous

  ${{
    place: {
      first: "rounded-t-2xl",
      alone: "rounded-2xl",
    },
    marked: "bg-accent-tint",
  }}
`;

const Inset = tiwi(Column)`
  mx-3
`;

//
// Component.
//

const DEVICE_ICONS = { headphones, keyboard: keyboardIcon, mouse: keyboardIcon, speaker } as const;
const SIGNAL_ICONS = [wifiZero, wifiLow, wifiHigh, wifi] as const;
const KIND_ICONS = [camera, mic, screenShare, mapPin, folderOpen] as const;
const ACCOUNT_HUES: readonly Hue[] = ["red", "sky", "silver"];
// The same as this page would name them in English, as Languages You Type In does.
const ENGLISH: Readonly<Record<string, string>> = { Deutsch: "German", Español: "Spanish", Français: "French", Italiano: "Italian", "Português (Brasil)": "Portuguese (Brazil)", 한국어: "Korean", 简体中文: "Chinese (Simplified)" };

const LANGUAGES = ["English (US)", "Deutsch", "Español", "Français", "Italiano", "Português (Brasil)", "한국어", "简体中文"] as const;
const APP_HUES: readonly Hue[] = ["sky", "green", "pink", "amber", "violet", "indigo"];

export const CustomSetting: FC<CustomSettingProps> = props => {
  const { setting, values, isMarked, testID, onChange, onOpenApp } = props;
  const system = useSystem();
  const [isGoingBack, setIsGoingBack] = useState(false);
  const id = setting.id;
  const get = (key: string, fallback: SettingValue) => values.get(key) ?? fallback;
  const set = (key: string) => (v: SettingValue) => onChange(key, v);
  const battery = useBatteryStatus();
  const lastFull = battery.status === "battery" ? system.batteryLastFull : undefined;
  const range = get("battery.range", "day") === "days" ? "days" : "day";
  const selectedValue = Number(get("battery.selected", -1));
  const selected = selectedValue >= 0 ? selectedValue : undefined;

  switch (id) {
    case "wifi.networks":
      return (
        <ItemRows testID={testID} isMarked={isMarked} items={system.networks.map((n) => ({
          id: n.name, title: n.name, spoken: strings.signal(n.name, n.bars), glyph: SIGNAL_ICONS[n.bars], detail: n.isConnected ? strings.connected : undefined, value: n.isSecured ? strings.secured : strings.open_network,
        }))} />
      );
    case "bt.devices":
      return <ItemRows testID={testID} isMarked={isMarked} items={system.devices.map((d) => ({ id: d.name, title: d.name, glyph: DEVICE_ICONS[d.kind], detail: d.state }))} />;
    case "printers.list":
      return <ItemRows testID={testID} isMarked={isMarked} items={system.printers.map((p) => ({ id: p, title: p, glyph: printer, detail: "Default, Ready" }))} />;
    case "appearance.mode":
      return (
        <SectionRow label={setting.title} isWide isLabelOfControl isMarked={isMarked} testID={testID}>
          <ModeChooser label={setting.title} value={String(get(id, "auto"))} wallpaper={String(get("wallpaper.picker", FIRST_WALLPAPER))} accent={accentOf(values)} testID={`${testID}-choices`} onChange={set(id)} />
        </SectionRow>
      );
    case "appearance.accent":
      return (
        <SectionRow label={setting.title} isMarked={isMarked} testID={testID}>
          <AccentChooser value={String(get(id, "Yellow"))} testID={`${testID}-swatches`} onChange={set(id)} />
        </SectionRow>
      );
    case "wallpaper.picker": {
      const desktop = String(get(id, FIRST_WALLPAPER));
      const isSame = get("wallpaper.lock", true) === true;
      return (
        <Part role="none" $place="first" $marked={isMarked}>
          <Inset role="none">
            <WallpaperPreviews desktop={desktop} lock={isSame ? desktop : String(get("wallpaper.lockPicker", desktop))} isLockBlurred={get("wallpaper.lockBlur", true) === true}
              place={isSame ? undefined : get("wallpaper.place", "lock") === "lock" ? "lock" : "desktop"} isDark={isDarkIn(values)} accent={accentOf(values)} testID={testID} onChoosePlace={set("wallpaper.place")} />
          </Inset>
        </Part>
      );
    }
    case "notif.apps":
      return (
        <ItemRows testID={testID} isMarked={isMarked} onToggle={(app, v) => onChange(`notif.app.${app}`, v)} items={system.apps.map((a, i) => ({
          id: a.id, title: a.name, tile: { icon: appWindow, hue: APP_HUES[i % APP_HUES.length]! }, detail: get(`notif.app.${a.id}`, a.id !== "music") ? "Banners" : "Off",
          isOn: get(`notif.app.${a.id}`, a.id !== "music") === true,
        }))} />
      );
    case "kb.layouts": {
      const added = get("kb.added", "");
      const typing = added === "" ? system.typing : [...system.typing, { name: String(added), way: strings.typingLayout(String(added)) }];
      return <ItemRows testID={testID} isMarked={isMarked} items={typing.map((l) => ({ id: l.name, title: l.name, detail: l.way, goesIn: true }))} />;
    }
    case "lang.primary": {
      const language = String(get(id, "English (US)"));
      const spoken = ENGLISH[language] ?? language;
      const canType = [...system.typing.map((l) => l.name), get("kb.added", "")].some((name) => name !== "" && spoken.startsWith(String(name)));
      return (
        <SectionRows>
          <SectionRow label={setting.title} isLabelOfControl isMarked={isMarked} testID={testID}>
            <Select label={setting.title} value={language} options={LANGUAGES.map((l) => ({ value: l, label: l }))} testID={`${testID}-select`} onChange={set(id)} />
          </SectionRow>
          {!canType && (
            <SectionRow label={strings.typeToo(spoken)} detail={strings.typeTooNote} testID={`${testID}-type`}>
              <Button testID={`${testID}-type-add`} onPress={() => onChange("kb.added", spoken)}>{strings.addKeyboard}</Button>
            </SectionRow>
          )}
        </SectionRows>
      );
    }
    case "you.card":
      return (
        <SectionRow label={system.userName} detail={`${system.userAddress}, Administrator`} picture={<PersonDisc initials={system.userInitials} size="large" />} isMarked={isMarked} testID={testID}>
          <Button testID={`${testID}-edit`}>{strings.changePicture}</Button>
        </SectionRow>
      );
    case "people.list":
      return <ItemRows testID={testID} isMarked={isMarked} items={system.people.map((p) => ({ id: p.name, title: p.name, initials: p.initials, detail: p.role, goesIn: true }))} />;
    case "accounts.list":
      return (
        <ItemRows testID={testID} isMarked={isMarked} items={system.accounts.map((a, i) => ({
          id: a.id, title: a.provider, tile: { icon: accountsGlyph, hue: ACCOUNT_HUES[i % ACCOUNT_HUES.length]! }, detail: `${a.address}. ${strings.fills(a.fills.join(", "))}`, goesIn: true,
        }))} />
      );
    case "backup.status": {
      const { state, progress, last, reason, destination, next } = system.backup;
      // Backups made by hand have no next one.
      const coming = next[String(get("backup.often", "Every Hour"))];
      const then = coming != null ? ` ${strings.nextBackup(coming)}.` : "";
      return (
        <StatusPanel icon={backupGlyph} hue="green" isMarked={isMarked} testID={testID}
          headline={state === "running" ? strings.backingUp(Math.round((progress ?? 0) * 100)) : state === "failed" ? strings.backupFailed : state === "none" ? strings.backupNone : strings.backedUp(last)}
          detail={state === "none" ? undefined : state === "failed" ? `${reason}${then}` : `${strings.backupTo(destination)}${then}`}
          meter={state === "running" ? progress : undefined}
          isWarning={state === "failed"}
          action={state === "none" ? strings.setUpBackup : state === "running" ? undefined : strings.backUpNow} />
      );
    }
    case "updates.status": {
      const { state, progress, version, newVersion = "", checked } = system.update;
      return (
        <StatusPanel icon={updateGlyph} hue="cyan" isMarked={isMarked} testID={testID}
          headline={state === "ready" ? strings.updateReady(newVersion) : state === "downloading" ? strings.downloading(newVersion, Math.round((progress ?? 0) * 100)) : strings.upToDate(version)}
          detail={state === "ready" ? strings.updateReadyDetail : strings.checked(checked)}
          meter={state === "downloading" ? progress : undefined}
          action={state === "ready" ? strings.restartNow : state === "current" ? strings.checkNow : undefined} />
      );
    }
    case "updates.previous":
      return (
        <SectionRow label={strings.goBackTitle(system.update.previous)} detail={strings.goBackDetail(system.update.previous, system.update.previousDate)} isMarked={isMarked} testID={testID}>
          <Button testID={`${testID}-button`} onPress={() => setIsGoingBack(true)}>{strings.goBackButton}</Button>
          {isGoingBack ? (
            <Dialog title={strings.goBackDialogTitle} description={strings.goBackDialogBody(system.update.previous, system.update.version)} confirmLabel={strings.goBackConfirm}
              cancelLabel={strings.cancel} testID={`${testID}-dialog`} onConfirm={() => setIsGoingBack(false)} onCancel={() => setIsGoingBack(false)} />
          ) : null}
        </SectionRow>
      );
    case "apps.list":
      return (
        <ItemRows testID={testID} isMarked={isMarked} onOpen={onOpenApp} items={system.apps.map((a, i) => ({
          id: a.id, title: a.name, tile: { icon: appWindow, hue: APP_HUES[i % APP_HUES.length]! }, value: a.size, isAlignedNumber: true, goesIn: true,
        }))} />
      );
    case "privacy.kinds":
      return (
        <ItemRows testID={testID} isMarked={isMarked} items={strings.kinds.map((kind, i) => {
          const users = system.apps.filter((a) => (i === 0 && a.camera) || (i === 1 && a.microphone)).map((a) => a.name);
          return { id: kind, title: kind, glyph: KIND_ICONS[i]!, detail: users.length > 0 ? users.join(", ") : "No apps", goesIn: true };
        })} />
      );
    case "agents.spendMonth":
    case "agents.spendList": {
      // Money can only grow on what is paid by use; a plan's limit is its company's.
      const paid = system.agentAccounts.filter((a) => a.state === "ready" && a.spent != null);
      const total = `$${paid.reduce((sum, a) => sum + Number(a.spent!.slice(1)), 0).toFixed(2)}`;
      const limitOf = (id: string) => String(get(`agents.limit.${id}`, id === "claude-work" ? "$40 a Month" : "No Limit"));
      const isList = setting.id === "agents.spendList";
      return (
        <SectionRows>
          <SectionRow label={strings.spentInMonth(total, system.agentMonth)} detail={strings.paidByUse} isMarked={isMarked} testID={`${testID}-total`} />
          {paid.map((a) => (isList ? (
            <SectionRow key={a.id} label={`${a.program}, ${a.name}`} detail={limitOf(a.id) === "No Limit" ? strings.noOwnLimit(a.spent!) : strings.stopsAt(a.spent!, limitOf(a.id).replace(" a Month", ""))} testID={`${testID}-${a.id}`} onPress={() => {}} />
          ) : (
            <SectionRow key={a.id} label={`${a.program}, ${a.name}`} detail={strings.spentThisMonth(a.spent!)} isLabelOfControl testID={`${testID}-${a.id}`}>
              <Select label={strings.ownLimit(`${a.program}, ${a.name}`)} options={["No Limit", "$20 a Month", "$40 a Month"].map((o) => ({ value: o, label: o }))} value={limitOf(a.id)}
                testID={`${testID}-${a.id}-limit`} onChange={(v) => onChange(`agents.limit.${a.id}`, v)} />
            </SectionRow>
          )))}
          {isList ? system.agentAccounts.filter((a) => a.used != null).map((a) => (
            <SectionRow key={a.id} label={`${a.program}, ${a.name}`} detail={strings.planLine(a.used!.percent, a.used!.again)} testID={`${testID}-${a.id}`} onPress={() => {}} />
          )) : null}
        </SectionRows>
      );
    }
    case "agents.plans":
      return (
        <SectionRows>
          {system.agentAccounts.filter((a) => a.used != null).map((a) => (
            <SectionRow key={a.id} label={`${a.program}, ${a.name}`} detail={strings.planAgain(a.used!.again)} value={strings.planUsed(a.used!.percent)} isMarked={isMarked} testID={`${testID}-${a.id}`} />
          ))}
        </SectionRows>
      );
    case "agents.accounts":
      return <AgentAccountRows accounts={system.agentAccounts} isMarked={isMarked} testID={testID} />;
    case "agents.apps":
      return (
        <ItemRows testID={testID} isMarked={isMarked} onToggle={(app, v) => onChange(`agents.app.${app}`, v)} items={strings.agentApps.map(([app, isAllowed], i) => {
          const isOn = get(`agents.app.${app}`, isAllowed) === true;
          return { id: app, title: app, tile: { icon: appWindow, hue: APP_HUES[i % APP_HUES.length]! }, detail: isOn ? strings.agentMayUse : strings.agentMayNot, isOn };
        })} />
      );
    case "storage.resetMe":
    case "storage.erase":
      return <StartOverRow setting={setting} isMarked={isMarked} testID={testID} />;
    case "battery.status":
      return (
        <Part role="none" $place="first" $marked={isMarked}>
          <Inset role="none"><BatteryBar battery={battery} lastFull={lastFull} testID={testID} /></Inset>
        </Part>
      );
    case "battery.history":
      return battery.status !== "battery" ? (
        <SectionRow label={batteryLine(battery)} detail={battery.status === "noService" ? strings.batteryComesBack : undefined} isMarked={isMarked} testID={testID} />
      ) : (
        <Part role="none" $place={system.batteryLastSleep != null ? "first" : "alone"} $marked={isMarked}>
          <Inset role="none"><BatteryHistory record={system.batteryRecord} range={range} selected={selected} testID={testID} onChange={onChange} /></Inset>
        </Part>
      );
    case "battery.lastSleep":
      return system.batteryLastSleep ? <SectionRow label={strings.lastSleep} detail={system.batteryLastSleep.when} value={strings.lastSleepUsed(system.batteryLastSleep.percent)} isMarked={isMarked} testID={testID} /> : null;
    case "battery.usage":
      return system.batteryRecord ? <BatteryUsage record={system.batteryRecord} range={range} selected={selected} isMarked={isMarked} testID={testID} /> : null;
    case "battery.health":
      return battery.status === "battery" ? <BatteryHealth capacity={battery.health} cycles={battery.chargeCycles} wattHours={system.batteryWattHours} isMarked={isMarked} testID={testID} /> : null;
    case "storage.bar":
      return system.storage ? (
        <Part role="none" $place="alone" $marked={isMarked}>
          <Inset role="none"><StorageBar account={system.storage.account} diskSize={system.storage.diskSize} testID={testID} /></Inset>
        </Part>
      ) : null;
    case "about.summary":
      return <SectionRow label={system.computer.name} detail={`${system.computer.model}, ${system.computer.chip}, ${system.computer.memory}`} picture={<AreaTile icon={laptop} hue="silver" size="large" />} isMarked={isMarked} testID={testID} />;
    default:
      return null;
  }
};
