// The settings that are more than a value: lists (networks, devices, accounts, apps, the kinds
// of access), the states the system reports (backup, update, battery, disk), the pictures
// (light or dark, the wallpaper, the display's size) and the cards (you, this computer). Each
// reads what it shows from the system's controller and its value from the window's.
import { useState, type FC } from "react";
import { tiwi } from "@rouge-kit/style";
import { appWindow, camera, folderOpen, headphones, keyboard as keyboardIcon, layers, mapPin, mic, printer, screenShare, speaker, wifi, wifiHigh, wifiLow, wifiZero, laptop } from "@rouge-kit/icons";
import { Button, Column, Dialog, SectionRow, SegmentedControl } from "@rouge-kit/components";
import type { Hue, Setting } from "./catalog.ts";
import type { SettingValue } from "./useSettingValues.ts";
import { batteryLine } from "./shown.ts";
import { useBatteryStatus } from "./useBatteryStatus.ts";
import { useSystem } from "./useSystem.ts";
import { accountsGlyph, backupGlyph, powerGlyph, updateGlyph } from "./glyphs.ts";
import { AccentChooser } from "./accentChooser.tsx";
import { AreaTile } from "./areaTile.tsx";
import { BatteryHealth } from "./batteryHealth.tsx";
import { BatteryHistory } from "./batteryHistory.tsx";
import { BatteryUsage } from "./batteryUsage.tsx";
import { ItemRows } from "./itemRows.tsx";
import { PersonDisc } from "./personDisc.tsx";
import { PictureChoices } from "./pictureChoices.tsx";
import { ScaleChooser } from "./scaleChooser.tsx";
import { StatusPanel } from "./statusPanel.tsx";
import { StorageBar } from "./storageBar.tsx";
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
    first: "rounded-t-2xl",
    alone: "rounded-2xl",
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
const KIND_ICONS = [camera, mic, screenShare, mapPin, folderOpen, layers] as const;
const ACCOUNT_HUES: readonly Hue[] = ["red", "sky", "silver"];
const APP_HUES: readonly Hue[] = ["sky", "green", "pink", "amber", "violet", "indigo"];

export const CustomSetting: FC<CustomSettingProps> = props => {
  const { setting, values, isMarked, testID, onChange, onOpenApp } = props;
  const system = useSystem();
  const [isGoingBack, setIsGoingBack] = useState(false);
  const id = setting.id;
  const get = (key: string, fallback: SettingValue) => values.get(key) ?? fallback;
  const set = (key: string) => (v: SettingValue) => onChange(key, v);
  const battery = useBatteryStatus();
  const level = battery.status === "battery" ? battery.level : undefined;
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
    case "display.arrangement":
      return (
        <SectionRow label={setting.title} isMarked={isMarked} testID={testID}>
          <Button testID={`${testID}-arrange`}>{system.displays.length > 1 ? "Arrange…" : system.displays[0]!.name}</Button>
        </SectionRow>
      );
    case "display.scale":
      return (
        <SectionRow label={setting.title} isWide isMarked={isMarked} testID={testID}>
          <ScaleChooser step={Number(get("display.scale", 1))} testID={`${testID}-chooser`} onStep={set("display.scale")} />
        </SectionRow>
      );
    case "appearance.mode":
      return (
        <SectionRow label={setting.title} isWide isLabelOfControl isMarked={isMarked} testID={testID}>
          <PictureChoices label={setting.title} value={String(get(id, "auto"))} testID={`${testID}-choices`} onChange={set(id)} choices={[
            { value: "light", label: strings.light, picture: "light" },
            { value: "dark", label: strings.dark, picture: "dark" },
            { value: "auto", label: strings.automatic, picture: "auto" },
          ]} />
        </SectionRow>
      );
    case "appearance.accent":
      return (
        <SectionRow label={setting.title} isMarked={isMarked} testID={testID}>
          <AccentChooser value={String(get(id, "Yellow"))} testID={`${testID}-swatches`} onChange={set(id)} />
        </SectionRow>
      );
    case "wallpaper.picker":
      return (
        <SectionRow label={setting.title} isWide isLabelOfControl isMarked={isMarked} testID={testID}>
          <PictureChoices label={setting.title} value={String(get(id, "dunes"))} testID={`${testID}-choices`} onChange={set(id)} choices={[
            { value: "dunes", label: "Dunes", picture: "dunes" },
            { value: "gold", label: "Gold", picture: "gold" },
            { value: "dust", label: "Dust", picture: "dust" },
            { value: "bands", label: "Bands", picture: "bands" },
            { value: "night", label: "Night", picture: "night" },
          ]} />
        </SectionRow>
      );
    case "notif.apps":
      return (
        <ItemRows testID={testID} isMarked={isMarked} onToggle={(app, v) => onChange(`notif.app.${app}`, v)} items={system.apps.map((a, i) => ({
          id: a.id, title: a.name, tile: { icon: appWindow, hue: APP_HUES[i % APP_HUES.length]! }, detail: get(`notif.app.${a.id}`, a.id !== "music") ? "Banners" : "Off",
          isOn: get(`notif.app.${a.id}`, a.id !== "music") === true,
        }))} />
      );
    case "kb.modifier":
      return (
        <SectionRow label={setting.title} detail={`${strings.modifierNote} ${strings.modifierNow("Command", strings.builtInKeyboard)}`} isLabelOfControl isMarked={isMarked} testID={testID}>
          <SegmentedControl label={setting.title} value={String(get(id, "auto"))} testID={`${testID}-segments`} onChange={set(id)} options={[
            { value: "auto", label: strings.modifierAuto }, { value: "command", label: strings.modifierCommand }, { value: "control", label: strings.modifierControl },
          ]} />
        </SectionRow>
      );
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
      const { state, progress, last, reason, destination, oldest, next } = system.backup;
      return (
        <StatusPanel icon={backupGlyph} hue="green" isMarked={isMarked} testID={testID}
          headline={state === "running" ? strings.backingUp(Math.round((progress ?? 0) * 100)) : state === "failed" ? strings.backupFailed : state === "none" ? strings.backupNone : strings.backedUp(last)}
          detail={state === "none" ? undefined : state === "failed" ? reason : `${strings.backupTo(destination, oldest)} ${strings.nextBackup(next)}.`}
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
          id: a.id, title: a.name, tile: { icon: appWindow, hue: APP_HUES[i % APP_HUES.length]! }, value: a.size, goesIn: true,
        }))} />
      );
    case "privacy.kinds":
      return (
        <ItemRows testID={testID} isMarked={isMarked} items={strings.kinds.map((kind, i) => {
          const users = system.apps.filter((a) => (i === 0 && a.camera) || (i === 1 && a.microphone) || (i === 5 && a.isBackground)).map((a) => a.name);
          return { id: kind, title: kind, glyph: KIND_ICONS[i]!, detail: users.length > 0 ? users.join(", ") : "No apps", goesIn: true };
        })} />
      );
    case "agents.access":
      return <ItemRows testID={testID} isMarked={isMarked} items={strings.agentsReach.map(([what, how]) => ({ id: what!, title: what!, value: how!, goesIn: true }))} />;
    case "battery.status":
      return (
        <StatusPanel icon={powerGlyph} hue="green" headline={batteryLine(battery)} meter={level != null ? level / 100 : undefined} action={undefined} isMarked={isMarked} testID={testID}
          detail={battery.status === "noService" ? strings.batteryComesBack : lastFull != null ? strings.lastFull(lastFull) : undefined} />
      );
    case "battery.history":
      return battery.status !== "battery" ? (
        <SectionRow label={batteryLine(battery)} detail={battery.status === "noService" ? strings.batteryComesBack : undefined} isMarked={isMarked} testID={testID} />
      ) : (
        <Part role="none" $first={system.batteryLastSleep != null} $alone={system.batteryLastSleep == null} $marked={isMarked}>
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
        <Part role="none" $alone $marked={isMarked}>
          <Inset role="none"><StorageBar account={system.storage.account} diskSize={system.storage.diskSize} testID={testID} /></Inset>
        </Part>
      ) : null;
    case "about.summary":
      return <SectionRow label={system.computer.name} detail={`${system.computer.model}, ${system.computer.chip}, ${system.computer.memory}`} picture={<AreaTile icon={laptop} hue="silver" size="large" />} isMarked={isMarked} testID={testID} />;
    default:
      return null;
  }
};
