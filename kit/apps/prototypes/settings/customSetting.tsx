// The settings that are more than a value: lists (networks, devices, accounts, apps, the kinds
// of access), the states the system reports (backup, update, battery, disk), the pictures
// (light or dark, the wallpaper, the display's size) and the cards (you, this computer). Each
// reads what it shows from the system's controller and its value from the window's.
import { useState, type FC } from "react";
import { tiwi } from "@rouge-kit/style";
import { appWindow, camera, folderOpen, headphones, keyboard as keyboardIcon, layers, mapPin, mic, printer, screenShare, speaker, wifi, wifiHigh, wifiLow, wifiZero, laptop } from "@rouge-kit/icons";
import { Button, Column, Dialog, SegmentedControl } from "@rouge-kit/components";
import type { Hue, Setting } from "./catalog.ts";
import type { SettingValue } from "./useSettingValues.ts";
import { batteryLine } from "./shown.ts";
import { useBatteryStatus } from "./useBatteryStatus.ts";
import { useSystem } from "./useSystem.ts";
import { accountsGlyph, backupGlyph, powerGlyph, updateGlyph } from "./glyphs.ts";
import { AccentChooser } from "./accentChooser.tsx";
import { BatteryHealth } from "./batteryHealth.tsx";
import { BatteryHistory } from "./batteryHistory.tsx";
import { BatteryUsage } from "./batteryUsage.tsx";
import { FormRow } from "./formRow.tsx";
import { ItemRows } from "./itemRows.tsx";
import { PersonCard } from "./personCard.tsx";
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
  readonly isFirst: boolean;
  readonly isMarked: boolean;
  readonly testID: string;
  readonly onChange: (id: string, value: SettingValue) => void;
  readonly onOpenApp: (id: string) => void;
}

//
// Style.
//

// A part of a group that is not a plain row: the group's hairline above it unless it is first,
// and the mark of a search result.
const Part = tiwi(Column)`
  self-stretch

  ${{
    rule: `
      border-t
      border-line-0
    `,
    marked: `
      rounded-lg
      corner-continuous
      bg-accent-tint
      -mx-3
      px-3
    `,
  }}
`;

const Value = tiwi.text`
  text-xs
  text-secondary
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
  const { setting, values, isFirst, isMarked, testID, onChange, onOpenApp } = props;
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

  return (
    <Part role="none" $rule={!isFirst} $marked={isMarked} testID={testID}>
      {id === "wifi.networks" ? (
        <ItemRows testID={`${testID}-list`} items={system.networks.map((n) => ({
          id: n.name, title: n.name, spoken: strings.signal(n.name, n.bars), glyph: SIGNAL_ICONS[n.bars], detail: n.isConnected ? strings.connected : undefined, value: n.isSecured ? strings.secured : strings.open_network,
        }))} />
      ) : null}
      {id === "bt.devices" ? (
        <ItemRows testID={`${testID}-list`} items={system.devices.map((d) => ({ id: d.name, title: d.name, glyph: DEVICE_ICONS[d.kind], detail: d.state }))} />
      ) : null}
      {id === "printers.list" ? <ItemRows testID={`${testID}-list`} items={system.printers.map((p) => ({ id: p, title: p, glyph: printer, detail: "Default, Ready" }))} /> : null}
      {id === "display.arrangement" ? (
        <FormRow label={setting.title} description={undefined} isFirst testID={`${testID}-row`}>
          <Button size="small" testID={`${testID}-arrange`}>{system.displays.length > 1 ? "Arrange…" : system.displays[0]!.name}</Button>
        </FormRow>
      ) : null}
      {id === "display.scale" ? (
        <FormRow label={setting.title} description={undefined} isFirst isWide testID={`${testID}-row`}>
          <ScaleChooser step={Number(get("display.scale", 1))} testID={`${testID}-chooser`} onStep={set("display.scale")} />
        </FormRow>
      ) : null}
      {id === "appearance.mode" ? (
        <FormRow label={setting.title} description={undefined} isFirst isWide testID={`${testID}-row`}>
          <PictureChoices label={setting.title} value={String(get(id, "auto"))} testID={`${testID}-choices`} onChange={set(id)} choices={[
            { value: "light", label: strings.light, picture: "light" },
            { value: "dark", label: strings.dark, picture: "dark" },
            { value: "auto", label: strings.automatic, picture: "auto" },
          ]} />
        </FormRow>
      ) : null}
      {id === "appearance.accent" ? (
        <FormRow label={setting.title} description={undefined} isFirst testID={`${testID}-row`}>
          <AccentChooser value={String(get(id, "Yellow"))} testID={`${testID}-swatches`} onChange={set(id)} />
        </FormRow>
      ) : null}
      {id === "wallpaper.picker" ? (
        <FormRow label={setting.title} description={undefined} isFirst isWide testID={`${testID}-row`}>
          <PictureChoices label={setting.title} value={String(get(id, "dunes"))} testID={`${testID}-choices`} onChange={set(id)} choices={[
            { value: "dunes", label: "Dunes", picture: "dunes" },
            { value: "gold", label: "Gold", picture: "gold" },
            { value: "dust", label: "Dust", picture: "dust" },
            { value: "bands", label: "Bands", picture: "bands" },
            { value: "night", label: "Night", picture: "night" },
          ]} />
        </FormRow>
      ) : null}
      {id === "notif.apps" ? (
        <ItemRows testID={`${testID}-list`} onToggle={(app, v) => onChange(`notif.app.${app}`, v)} items={system.apps.map((a, i) => ({
          id: a.id, title: a.name, tile: { icon: appWindow, hue: APP_HUES[i % APP_HUES.length]! }, detail: get(`notif.app.${a.id}`, a.id !== "music") ? "Banners" : "Off",
          isOn: get(`notif.app.${a.id}`, a.id !== "music") === true,
        }))} />
      ) : null}
      {id === "kb.modifier" ? (
        <FormRow label={setting.title} description={`${strings.modifierNote} ${strings.modifierNow("Command", strings.builtInKeyboard)}`} isFirst testID={`${testID}-row`}>
          <SegmentedControl label={setting.title} size="small" value={String(get(id, "auto"))} testID={`${testID}-segments`} onChange={set(id)} options={[
            { value: "auto", label: strings.modifierAuto }, { value: "command", label: strings.modifierCommand }, { value: "control", label: strings.modifierControl },
          ]} />
        </FormRow>
      ) : null}
      {id === "you.card" ? <PersonCard name={system.userName} lines={[system.userAddress, "Administrator"]} initials={system.userInitials} tile={undefined} action={strings.changePicture} testID={`${testID}-card`} /> : null}
      {id === "people.list" ? (
        <ItemRows testID={`${testID}-list`} items={system.people.map((p) => ({ id: p.name, title: p.name, initials: p.initials, detail: p.role, goesIn: true }))} />
      ) : null}
      {id === "accounts.list" ? (
        <ItemRows testID={`${testID}-list`} items={system.accounts.map((a, i) => ({
          id: a.id, title: a.provider, tile: { icon: accountsGlyph, hue: ACCOUNT_HUES[i % ACCOUNT_HUES.length]! }, detail: `${a.address}. ${strings.fills(a.fills.join(", "))}`, goesIn: true,
        }))} />
      ) : null}
      {id === "backup.status" ? (
        <StatusPanel icon={backupGlyph} hue="green" testID={`${testID}-status`}
          headline={system.backup.state === "running" ? strings.backingUp(Math.round((system.backup.progress ?? 0) * 100)) : system.backup.state === "failed" ? strings.backupFailed : system.backup.state === "none" ? strings.backupNone : strings.backedUp(system.backup.last)}
          detail={system.backup.state === "none" ? undefined : system.backup.state === "failed" ? system.backup.reason : `${strings.backupTo(system.backup.destination, system.backup.oldest)} ${strings.nextBackup(system.backup.next)}.`}
          meter={system.backup.state === "running" ? system.backup.progress : undefined}
          isWarning={system.backup.state === "failed"}
          action={system.backup.state === "none" ? strings.setUpBackup : system.backup.state === "running" ? undefined : strings.backUpNow} />
      ) : null}
      {id === "updates.status" ? (
        <StatusPanel icon={updateGlyph} hue="cyan" testID={`${testID}-status`}
          headline={system.update.state === "ready" ? strings.updateReady(system.update.newVersion ?? "") : system.update.state === "downloading" ? strings.downloading(system.update.newVersion ?? "", Math.round((system.update.progress ?? 0) * 100)) : strings.upToDate(system.update.version)}
          detail={system.update.state === "ready" ? strings.updateReadyDetail : strings.checked(system.update.checked)}
          meter={system.update.state === "downloading" ? system.update.progress : undefined}
          action={system.update.state === "ready" ? strings.restartNow : system.update.state === "current" ? strings.checkNow : undefined} />
      ) : null}
      {id === "updates.previous" ? (
        <FormRow label={strings.goBackTitle(system.update.previous)} description={strings.goBackDetail(system.update.previous, system.update.previousDate)} isFirst testID={`${testID}-row`}>
          <Button size="small" testID={`${testID}-button`} onPress={() => setIsGoingBack(true)}>{strings.goBackButton}</Button>
          {isGoingBack ? (
            <Dialog title={strings.goBackDialogTitle} description={strings.goBackDialogBody(system.update.previous, system.update.version)} confirmLabel={strings.goBackConfirm}
              cancelLabel={strings.cancel} testID={`${testID}-dialog`} onConfirm={() => setIsGoingBack(false)} onCancel={() => setIsGoingBack(false)} />
          ) : null}
        </FormRow>
      ) : null}
      {id === "apps.list" ? (
        <ItemRows testID={`${testID}-list`} onOpen={onOpenApp} items={system.apps.map((a, i) => ({
          id: a.id, title: a.name, tile: { icon: appWindow, hue: APP_HUES[i % APP_HUES.length]! }, value: a.size, goesIn: true,
        }))} />
      ) : null}
      {id === "privacy.kinds" ? (
        <ItemRows testID={`${testID}-list`} items={strings.kinds.map((kind, i) => {
          const users = system.apps.filter((a) => (i === 0 && a.camera) || (i === 1 && a.microphone) || (i === 5 && a.isBackground)).map((a) => a.name);
          return { id: kind, title: kind, glyph: KIND_ICONS[i]!, detail: users.length > 0 ? users.join(", ") : "No apps", goesIn: true };
        })} />
      ) : null}
      {id === "agents.access" ? (
        <ItemRows testID={`${testID}-list`} items={strings.agentsReach.map(([what, how]) => ({ id: what!, title: what!, value: how!, goesIn: true }))} />
      ) : null}
      {id === "battery.status" ? (
        <StatusPanel icon={powerGlyph} hue="green" headline={batteryLine(battery)} meter={level != null ? level / 100 : undefined} action={undefined} testID={`${testID}-status`}
          detail={battery.status === "noService" ? strings.batteryComesBack : lastFull != null ? strings.lastFull(lastFull) : undefined} />
      ) : null}
      {id === "battery.history" ? (
        <BatteryHistory record={system.batteryRecord} range={range} selected={selected} testID={`${testID}-history`} onChange={onChange} />
      ) : null}
      {id === "battery.lastSleep" && system.batteryLastSleep ? (
        <FormRow label={strings.lastSleep} description={system.batteryLastSleep.when} isFirst testID={`${testID}-row`}>
          <Value>{strings.lastSleepUsed(system.batteryLastSleep.percent)}</Value>
        </FormRow>
      ) : null}
      {id === "battery.usage" && system.batteryRecord ? <BatteryUsage record={system.batteryRecord} range={range} selected={selected} testID={`${testID}-usage`} /> : null}
      {id === "battery.health" && battery.status === "battery" ? (
        <BatteryHealth capacity={battery.health} cycles={battery.chargeCycles} wattHours={system.batteryWattHours} testID={`${testID}-health`} />
      ) : null}
      {id === "storage.bar" && system.storage ? <StorageBar account={system.storage.account} diskSize={system.storage.diskSize} testID={`${testID}-bar`} /> : null}
      {id === "about.summary" ? (
        <PersonCard name={system.computer.name} initials={undefined} tile={{ icon: laptop, hue: "silver" }} action={undefined} testID={`${testID}-card`}
          lines={[system.computer.model, `${system.computer.chip}, ${system.computer.memory}`, `Version ${system.computer.version}`]} />
      ) : null}
    </Part>
  );
};
