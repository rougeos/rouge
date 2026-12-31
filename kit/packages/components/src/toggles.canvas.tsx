// Switch, checkbox, radio group and segmented control in every state.
import type { FC, ReactNode } from "react";
import { entry, variants } from "@rouge-kit/canvas";
import { tiwi } from "@rouge-kit/style";
import { alignLeft, alignCenter, alignRight, list, layoutGrid } from "@rouge-kit/icons";
import { Switch } from "./switch.tsx";
import { Checkbox } from "./checkbox.tsx";
import { RadioGroup } from "./radioGroup.tsx";
import { OnAccent } from "./selection-look.ts";
import { SegmentedControl } from "./segmentedControl.tsx";
import { Text } from "./text.tsx";
import { Preview, type ForcedState } from "./preview.tsx";


//
// Constants.
//

const states: Record<string, { forceState?: ForcedState[]; isDisabled?: boolean }> = {
  Rest: {},
  Pressed: { forceState: ["press"] },
  Focus: { forceState: ["focus"] },
  Disabled: { isDisabled: true },
};

const CHECKS: Record<string, { isChecked?: boolean; isMixed?: boolean }> = { Off: { isChecked: false }, On: { isChecked: true }, Mixed: { isMixed: true } };

//
// Props.
//

interface SettingsListProps {
  readonly isPressed?: boolean;
}

interface PlacesProps {
  /** The controls shown in each place; the name is that place's part of their test ids. */
  readonly children: (place: string) => ReactNode;
}

//
// Style.
//

const Note640 = tiwi.text`
  text-xs
  text-secondary
  whitespace-normal
  mt-4
  w-[640px]
`;

const Note520 = tiwi.text`
  text-xs
  text-secondary
  whitespace-normal
  mt-4
  w-[520px]
`;

const RadioRow = tiwi.view`
  flex
  flex-row
  gap-10
`;

const Segments = tiwi.view`
  flex
  flex-col
  gap-4
`;

const AlignBox = tiwi.view`
  w-40
`;

const List = tiwi.view`
  flex
  flex-col
  w-[360px]
`;

const SwitchRow = tiwi.view`
  flex
  flex-col
  justify-center
  min-h-9
  pt-1.5
  pb-1.25
  border-b
  border-line-0
`;

const AppearanceRow = tiwi.view`
  flex
  flex-row
  items-center
  justify-between
  min-h-9
  pt-1.5
  pb-1.25
`;

const Pair = tiwi.view`
  flex
  flex-row
  gap-10
`;

const Labeled = tiwi.view`
  flex
  flex-col
  gap-2
`;

const PlaceColumn = tiwi.view`
  flex
  flex-col
  gap-4
  mt-4
`;

const Place = tiwi.view`
  flex
  flex-row
  items-center
  gap-4
  w-[520px]
  px-3
  py-2
  rounded-lg
  corner-continuous
  text-primary
`;

const Panel = tiwi(Place)`
  bg-surface-3
`;

const Backdrop = tiwi.view`
  w-[520px]
  rounded-lg
  corner-continuous
  bg-linear-to-br
  from-[#3b82f6]
  via-[#a855f7]
  to-[#f59e0b]
`;

const Sidebar = tiwi(Place)`
  bg-material
  backdrop-material
`;

const Selected = tiwi(Place)`
  bg-accent
  text-accent-ink
`;

//
// Component.
//

const SettingsList: FC<SettingsListProps> = props => {
  const { isPressed } = props;
  return (
    <List>
      {/* Settings that take effect at once are switches, each with its visible label as part
          of its target; a checkbox belongs to a form that is applied with a button. */}
      {[["Wi-Fi", true], ["Bluetooth", false], ["Do Not Disturb", false], ["Show in Menu Bar", true]].map(([name, on]) => (
        <SwitchRow key={name as string}>
          <Switch isInitiallyChecked={on as boolean} forceState={isPressed ? ["press"] : undefined}>{name as string}</Switch>
        </SwitchRow>
      ))}
      <AppearanceRow>
        <Text>Appearance</Text>
        <SegmentedControl label="Appearance" defaultValue="auto" options={[{ value: "light", label: "Light" }, { value: "dark", label: "Dark" }, { value: "auto", label: "Auto" }]} />
      </AppearanceRow>
    </List>
  );
};


// The window, a panel, a sidebar's material and a row selected in the accent.
const Places: FC<PlacesProps> = props => {
  const { children } = props;
  return (
    <PlaceColumn>
      <Place>{children("window")}</Place>
      <Panel>{children("panel")}</Panel>
      <Backdrop>
        <Sidebar>{children("sidebar")}</Sidebar>
      </Backdrop>
      <OnAccent.Provider value>
        <Selected>{children("selected")}</Selected>
      </OnAccent.Provider>
    </PlaceColumn>
  );
};

//
// Entries.
//

export const Switches = entry("Switch", () => (
  <Preview>
    {variants(
      { Off: false, On: true },
      states,
      (on, s) => <Switch label="Wi-Fi" isChecked={on} forceState={s.forceState} isDisabled={s.isDisabled} />,
      { columnWidth: 80 },
    )}
    <Note640>Pressed: the thumb only, at once, knob-pressed (ours: #e6e6e6 in light, as the slider's knob, #d1d1d1 in dark); the track's colour does not change (macOS, measured: only the knob changes). A press from Space does not show on the thumb yet: the renderer reports pointer presses only. Turned on or off, the thumb moves on the reference's curve, 250 ms of cubic-bezier(0.34, 1.4, 0.64, 1) (about 5% past its rest, then back), the same both ways, and the track fades between the off fill and the accent over the same 250 ms, without bounce.</Note640>
  </Preview>
), { group: "Components/Switch", size: "content" });

export const Checkboxes = entry("Checkbox", () => (
  <Preview>
    {variants(
      CHECKS,
      states,
      (row, s) => <Checkbox isChecked={row.isChecked} isMixed={row.isMixed} forceState={s.forceState} isDisabled={s.isDisabled}>Remember</Checkbox>,
      { columnWidth: 110 },
    )}
    <Places>
      {place => (
        <>
          <Checkbox label="Off" testID={`${place}-off`} />
          <Checkbox label="Off, pressed" forceState={["press"]} testID={`${place}-off-pressed`} />
          <Checkbox label="On" isInitiallyChecked testID={`${place}-on`} />
          <Checkbox label="On, pressed" isInitiallyChecked forceState={["press"]} />
          <Checkbox label="Mixed" isMixed />
          <Checkbox label="Off, disabled" isDisabled />
          <Checkbox label="On, disabled" isInitiallyChecked isDisabled />
          <Checkbox label="On, focused" isInitiallyChecked forceState={["focus"]} />
        </>
      )}
    </Places>
    <Note520>Ours (the reference has no checkbox): a box of the control scale's size, radius 4 continuous. Off is flat: surface-1 with a line-2 edge. On and mixed are the accent lit from above, with no shadow (T1870), and a mark in the accent's ink; on a row selected in the accent they have a 1 pt inner edge. Pressed: fill-3 off, accent-active on. The label is part of the target.</Note520>
  </Preview>
), { group: "Components/Checkbox", size: "content" });

export const CheckboxesLong = entry("Checkbox: long labels", () => (
  <Preview>
    <List>
      <Checkbox size="large" isInitiallyChecked>I’ve saved the sample recovery key and kept it somewhere safe.</Checkbox>
      <Checkbox size="large">Ich habe den Wiederherstellungsschlüssel gespeichert und bewahre ihn an einem sicheren Ort auf.</Checkbox>
      <Checkbox forceState={["focus"]}>Send a report each time an app ends by itself, with the name of the app and what it was doing</Checkbox>
      <Checkbox size="large">Remember</Checkbox>
    </List>
    <Note520>A label that does not fit wraps and its row grows: what a person agrees to is never cut. The box stays on the first line, and every line is the target.</Note520>
  </Preview>
), { group: "Components/Checkbox", size: "content" });

export const Radios = entry("Radio group", () => (
  <Preview>
    <RadioRow>
      <RadioGroup label="Appearance" defaultValue="auto" options={[{ value: "light", label: "Light" }, { value: "dark", label: "Dark" }, { value: "auto", label: "Automatic" }]} />
      <RadioGroup label="Forced" defaultValue="b" forceOptionState={{ a: ["press"], b: ["focus"] }} options={[{ value: "a", label: "Pressed" }, { value: "b", label: "Focused, on" }, { value: "c", label: "Disabled", isDisabled: true }]} />
      <RadioGroup label="Disabled" defaultValue="x" isDisabled options={[{ value: "x", label: "On" }, { value: "y", label: "Off" }]} />
    </RadioRow>
    <Places>
      {place => (
        <>
          <RadioGroup label="Off" testID={`${place}-radio`} options={[{ value: "off", label: "Off" }]} />
          <RadioGroup label="On" defaultValue="on" testID={`${place}-radio`} options={[{ value: "on", label: "On" }]} />
          <RadioGroup label="Off, pressed" testID={`${place}-radio`} forceOptionState={{ held: ["press"] }} options={[{ value: "held", label: "Off, pressed" }]} />
          <RadioGroup label="On, pressed" defaultValue="a" forceOptionState={{ a: ["press"] }} options={[{ value: "a", label: "Pressed" }]} />
          <RadioGroup label="On, disabled" defaultValue="a" isDisabled options={[{ value: "a", label: "Disabled" }]} />
          <RadioGroup label="On, focused" defaultValue="a" forceOptionState={{ a: ["focus"] }} options={[{ value: "a", label: "Focused" }]} />
        </>
      )}
    </Places>
    <Note520>Ours: circles of the checkbox's size. Off is flat; on is the accent lit from above, as a checked box, with a dot in the accent's ink. Arrow keys move the selection; Tab enters at the selected option.</Note520>
  </Preview>
), { group: "Components/Radio group", size: "content" });

export const RadiosLong = entry("Radio group: long labels", () => (
  <Preview>
    <List>
      <RadioGroup label="Where the dock sits" defaultValue="b" options={[
        { value: "a", label: "At the bottom edge" },
        { value: "b", label: "At the bottom edge, centered, and hidden until the pointer reaches the edge of the screen or a window stops covering it (Recommended)" },
        { value: "c", label: "At the left edge, as a strip as tall as the screen, with the running apps at its top and the folders at its bottom" },
      ]} />
    </List>
    <Note520>A label that does not fit wraps and its row grows; an option is never cut. The circle stays on the first line.</Note520>
  </Preview>
), { group: "Components/Radio group", size: "content" });

export const Segmented = entry("Segmented control", () => (
  <Preview>
    <Segments>
      <SegmentedControl label="View" defaultValue="list" options={[{ value: "list", label: "List" }, { value: "grid", label: "Grid" }, { value: "columns", label: "Columns" }]} />
      <SegmentedControl label="View" defaultValue="list" options={[{ value: "list", label: "List", icon: list }, { value: "grid", label: "Grid", icon: layoutGrid }]} />
      <AlignBox><SegmentedControl label="Align" defaultValue="center" hasEqualSegments options={[{ value: "left", label: "Left", icon: alignLeft, isIconOnly: true }, { value: "center", label: "Center", icon: alignCenter, isIconOnly: true }, { value: "right", label: "Right", icon: alignRight, isIconOnly: true }]} /></AlignBox>
      <SegmentedControl label="Forced" defaultValue="a" forceOptionState={{ b: ["press"], c: ["focus"] }} options={[{ value: "a", label: "Selected" }, { value: "b", label: "Pressed" }, { value: "c", label: "Focused" }]} />
      <SegmentedControl label="One Disabled" defaultValue="a" options={[{ value: "a", label: "Day" }, { value: "b", label: "Week", isDisabled: true }, { value: "c", label: "Month" }]} />
      <SegmentedControl label="Disabled" defaultValue="a" isDisabled options={[{ value: "a", label: "Day" }, { value: "b", label: "Week" }, { value: "c", label: "Month" }]} />
    </Segments>
    <Note520>Ours: a 26 px fill-2 track, 2 px inset; the selected segment is surface-1 (dark: fill-4) with shadow-xs, radius 8 inside the track's 10. Arrow keys move focus, Space selects. A single disabled segment (Week) takes the disabled ink and is skipped, as AppKit's; the whole control disabled fades.</Note520>
  </Preview>
), { group: "Components/Segmented control", size: "content" });

export const Settings = entry("In a settings list", () => (
  <Preview>
    <Pair>
      <Labeled><Text $tone="secondary">Rest</Text><SettingsList /></Labeled>
      <Labeled><Text $tone="secondary">Pressed (a press on a label shows on its thumb)</Text><SettingsList isPressed /></Labeled>
    </Pair>
  </Preview>
), { group: "Components/Switch", size: "content" });
