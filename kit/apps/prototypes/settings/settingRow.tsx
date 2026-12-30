// One setting from the catalog, drawn as a row with the control its kind asks for: a switch
// (applies at once), a pop-up, a segmented control, a slider between two words, a button (a
// destructive one asks first, in a dialog with large controls), a value that goes one step in, a
// value that is only shown, or a control of its own (customSetting.tsx).
import { useState, type FC } from "react";
import { tiwi } from "@rouge-kit/style";
import { Button, Dialog, Row, SectionRow, SegmentedControl, Select, Slider, Switch, Tooltip } from "@rouge-kit/components";
import type { Setting } from "./catalog.ts";
import type { SettingValue } from "./useSettingValues.ts";
import { DangerButton } from "./dangerButton.tsx";
import { SavedSwitchRow } from "./savedSwitchRow.tsx";
import { CustomSetting } from "./customSetting.tsx";
import { appUpdatesNow, canChange } from "./shown.ts";
import { strings } from "./strings.ts";
import { useSystem } from "./useSystem.ts";

//
// Props.
//

interface SettingRowProps {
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

const SliderRow = tiwi(Row)`
  items-center
  gap-2
`;

const SliderBox = tiwi.view`
  w-[180px]
`;

const End = tiwi.text`
  text-[12px]
  text-secondary
  shrink-0
`;

//
// Component.
//

const CONFIRM: Record<string, { readonly title: string; readonly body: string; readonly confirm: string }> = {
  "app.uninstall": { title: strings.uninstallTitle, body: strings.uninstallBody, confirm: strings.uninstallConfirm },
};

export const SettingRow: FC<SettingRowProps> = props => {
  const { setting, values, isMarked, testID, onChange, onOpenApp } = props;
  const system = useSystem();
  const [isAsking, setIsAsking] = useState(false);
  const control = setting.control;
  const value = values.get(setting.id);
  // An app's own copy of a setting is named `id@app`; it asks as the setting does.
  const confirm = CONFIRM[setting.id.split("@")[0]!];

  if (control.kind === "custom") {
    return <CustomSetting setting={setting} values={values} isMarked={isMarked} testID={testID} onChange={onChange} onOpenApp={onOpenApp} />;
  }
  if (setting.id === "updates.apps") {
    return <SavedSwitchRow setting={setting} isOn={value === true} state={appUpdatesNow(values, system)} unreadable={strings.appUpdatesUnreadable} isMarked={isMarked} testID={testID} onChange={onChange} />;
  }

  if (setting.id === "net.signInPages") {
    const state = values.get("net.signInPages.answered") === true ? "ready" : system.signInPages;
    return <SavedSwitchRow setting={setting} isOn={value === true} state={state} unreadable={strings.signInPagesUnreadable} isMarked={isMarked} testID={testID} onChange={onChange} />;
  }

  // A row that goes a step in presses as a whole; its page is not drawn in the prototype.
  if (control.kind === "link") {
    return <SectionRow label={setting.title} detail={setting.description} value={control.value !== "" ? control.value : undefined} isMarked={isMarked} testID={testID} onPress={() => {}} />;
  }
  if (control.kind === "info") {
    return <SectionRow label={setting.title} detail={setting.description} value={control.value} isMarked={isMarked} testID={testID} />;
  }
  const isWaiting = !canChange(setting, values, system);
  // Grayed for who may not change it, and the pointer is told why.
  const isForAdministrators = setting.id === "updates.channel" && !system.isAdministrator;

  return (
    <SectionRow label={setting.title} detail={setting.description} isDisabled={isWaiting} isLabelOfControl={control.kind !== "button"} isMarked={isMarked} testID={testID}>
      {control.kind === "switch" ? (
        <Switch label={setting.title} isChecked={value === true} isDisabled={isWaiting} testID={`${testID}-switch`} onChange={(v) => onChange(setting.id, v)} />
      ) : null}
      {control.kind === "select" && isForAdministrators ? (
        <Tooltip label={strings.onlyAdministrator} testID={`${testID}-why`}>
          <Select label={setting.title} options={control.options.map((o) => ({ value: o, label: o }))} value={String(value)} isDisabled testID={`${testID}-select`} />
        </Tooltip>
      ) : null}
      {control.kind === "select" && !isForAdministrators ? (
        <Select label={setting.title} options={control.options.map((o) => ({ value: o, label: o }))} value={String(value)} testID={`${testID}-select`} onChange={(v) => onChange(setting.id, v)} />
      ) : null}
      {control.kind === "segmented" ? (
        <SegmentedControl label={setting.title} options={control.options.map((o) => ({ value: o, label: o }))} value={String(value)} testID={`${testID}-segments`} onChange={(v) => onChange(setting.id, v)} />
      ) : null}
      {control.kind === "slider" ? (
        <SliderRow role="none">
          <End>{control.ends[0]}</End>
          <SliderBox role="none">
            <Slider label={setting.title} value={Number(value)} min={0} max={1} testID={`${testID}-slider`} onChange={(v) => onChange(setting.id, v)} />
          </SliderBox>
          <End>{control.ends[1]}</End>
        </SliderRow>
      ) : null}
      {control.kind === "button" && control.isDestructive ? (
        <DangerButton label={control.label} testID={`${testID}-button`} onPress={() => setIsAsking(confirm != null)} />
      ) : null}
      {control.kind === "button" && !control.isDestructive ? <Button testID={`${testID}-button`}>{control.label}</Button> : null}
      {isAsking && confirm != null ? (
        <Dialog title={confirm.title} description={confirm.body} confirmLabel={confirm.confirm} cancelLabel={strings.cancel} isDestructive testID={`${testID}-dialog`}
          onConfirm={() => setIsAsking(false)} onCancel={() => setIsAsking(false)} />
      ) : null}
    </SectionRow>
  );
};
