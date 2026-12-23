// One setting from the catalog, drawn as a row with the control its kind asks for: a switch
// (applies at once), a pop-up, a segmented control, a slider between two words, a button (a
// destructive one asks first, in a dialog with large controls), a value that goes one step in, a
// value that is only shown, or a control of its own (customSetting.tsx).
import { useState, type FC } from "react";
import { tiwi } from "@rouge-kit/style";
import { chevronRight } from "@rouge-kit/icons";
import { Button, Dialog, Icon, Pressable, Row, SegmentedControl, Select, Slider, Switch } from "@rouge-kit/components";
import type { Setting } from "./catalog.ts";
import type { SettingValue } from "./useSettingValues.ts";
import { AppUpdatesRow } from "./appUpdatesRow.tsx";
import { CustomSetting } from "./customSetting.tsx";
import { FormRow } from "./formRow.tsx";
import { appUpdatesNow, canChange } from "./shown.ts";
import { strings } from "./strings.ts";
import { useSystem } from "./useSystem.ts";

//
// Props.
//

interface SettingRowProps {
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

const Value = tiwi(Row)`
  items-center
  gap-1
`;

const ValueText = tiwi.text`
  text-xs
  text-secondary
`;

const Chevron = tiwi.view`
  text-tertiary
`;

// A destructive action's button (LOCAL, for T279: "the destructive button"): the base button's
// shape with its words in the danger color.
const DangerButton = tiwi(Pressable)`
  flex
  flex-row
  min-w-0
  items-center
  h-6
  px-2.5
  rounded-md
  corner-continuous
  bg-fill-2
  active:bg-fill-3
`;

const DangerText = tiwi.text`
  text-xs
  text-danger
`;

//
// Component.
//

const CONFIRM: Record<string, { readonly title: string; readonly body: string; readonly confirm: string }> = {
  "storage.erase": { title: strings.eraseTitle, body: strings.eraseBody, confirm: strings.eraseConfirm },
  "storage.resetMe": { title: strings.resetTitle, body: strings.resetBody, confirm: strings.resetConfirm },
  "app.uninstall": { title: strings.uninstallTitle, body: strings.uninstallBody, confirm: strings.uninstallConfirm },
};

export const SettingRow: FC<SettingRowProps> = props => {
  const { setting, values, isFirst, isMarked, testID, onChange, onOpenApp } = props;
  const system = useSystem();
  const [isAsking, setIsAsking] = useState(false);
  const control = setting.control;
  const value = values.get(setting.id);
  // An app's own copy of a setting is named `id@app`; it asks as the setting does.
  const confirm = CONFIRM[setting.id.split("@")[0]!];

  if (control.kind === "custom") {
    return <CustomSetting setting={setting} values={values} isFirst={isFirst} isMarked={isMarked} testID={testID} onChange={onChange} onOpenApp={onOpenApp} />;
  }
  if (setting.id === "updates.apps") {
    return <AppUpdatesRow setting={setting} isOn={value === true} state={appUpdatesNow(values, system)} isFirst={isFirst} isMarked={isMarked} testID={testID} onChange={onChange} />;
  }

  return (
    <FormRow label={setting.title} description={setting.description} isFirst={isFirst} isMarked={isMarked} testID={testID}>
      {control.kind === "switch" ? (
        <Switch label={setting.title} isChecked={value === true} isDisabled={!canChange(setting, values, system)} size="small" testID={`${testID}-switch`} onChange={(v) => onChange(setting.id, v)} />
      ) : null}
      {control.kind === "select" ? (
        <Select label={setting.title} options={control.options.map((o) => ({ value: o, label: o }))} value={String(value)} size="small" testID={`${testID}-select`} onChange={(v) => onChange(setting.id, v)} />
      ) : null}
      {control.kind === "segmented" ? (
        <SegmentedControl label={setting.title} options={control.options.map((o) => ({ value: o, label: o }))} value={String(value)} size="small" testID={`${testID}-segments`} onChange={(v) => onChange(setting.id, v)} />
      ) : null}
      {control.kind === "slider" ? (
        <SliderRow role="none">
          <End>{control.ends[0]}</End>
          <SliderBox role="none">
            <Slider label={setting.title} value={Number(value)} min={0} max={1} size="small" testID={`${testID}-slider`} onChange={(v) => onChange(setting.id, v)} />
          </SliderBox>
          <End>{control.ends[1]}</End>
        </SliderRow>
      ) : null}
      {control.kind === "button" && control.isDestructive ? (
        <DangerButton label={control.label} testID={`${testID}-button`} onPress={() => setIsAsking(confirm != null)}>
          <DangerText>{control.label}</DangerText>
        </DangerButton>
      ) : null}
      {control.kind === "button" && !control.isDestructive ? <Button size="small" testID={`${testID}-button`}>{control.label}</Button> : null}
      {control.kind === "link" ? (
        <Value role="none">
          {control.value !== "" ? <ValueText>{control.value}</ValueText> : null}
          <Chevron role="none"><Icon icon={chevronRight} size={14} /></Chevron>
        </Value>
      ) : null}
      {control.kind === "info" ? <ValueText>{control.value}</ValueText> : null}
      {isAsking && confirm != null ? (
        <Dialog title={confirm.title} description={confirm.body} confirmLabel={confirm.confirm} cancelLabel={strings.cancel} isDestructive testID={`${testID}-dialog`}
          onConfirm={() => setIsAsking(false)} onCancel={() => setIsAsking(false)} />
      ) : null}
    </FormRow>
  );
};
