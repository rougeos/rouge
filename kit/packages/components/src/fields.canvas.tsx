// Text fields and key shortcuts.
import { entry, variants } from "@rouge-kit/canvas";
import { search, x } from "@rouge-kit/icons";
import { TextInput, TextArea } from "./fields.tsx";
import { IconButton, Button } from "./Button.tsx";
import { Shortcut } from "./Shortcut.tsx";
import { Text } from "./layout.tsx";
import { Preview } from "./preview.tsx";

const states: Record<string, { forceState?: "focus"[]; disabled?: boolean; value?: string }> = {
  Empty: {},
  Filled: { value: "Quarterly report" },
  Focus: { forceState: ["focus"], value: "Quarterly report" },
  Disabled: { disabled: true, value: "Quarterly report" },
};

export const TextInputs = entry("Text input", () => (
  <Preview>
    {variants(
      {
        Base: { variant: "base" as const },
        Primary: { variant: "primary" as const },
        Light: { variant: "light" as const },
        Invalid: { invalid: true },
        "Leading icon": { leading: search },
        "Trailing button": { trailing: <IconButton icon={x} label="Clear" size="tiny" /> },
      },
      states,
      (row, s) => <TextInput label="Name" placeholder="Name" {...row} {...s} />,
      { columnWidth: 150 },
    )}
  </Preview>
), { group: "Components/Text input", size: [840, 320] });

export const InputSizes = entry("Text input sizes, beside buttons", () => (
  <Preview>
    {variants(
      { Regular: "regular" as const, Large: "large" as const, "Extra large": "extraLarge" as const },
      undefined,
      (size) => (
        <view className="flex flex-row items-center gap-2 w-[360px]">
          <TextInput label="Search" placeholder="Search" size={size} leading={search} />
          <Button size={size} variant="primary">Find</Button>
        </view>
      ),
      { columnWidth: 380 },
    )}
  </Preview>
), { group: "Components/Text input", size: [560, 180] });

export const TextAreas = entry("Text area", () => (
  <Preview>
    <view className="flex flex-row gap-4">
      <view className="w-[260px]"><TextArea label="Message" placeholder="Write a message" /></view>
      <view className="w-[260px]"><TextArea label="Message" value={"Lines of text that wrap inside the field, to show its line height and its padding against the frame."} forceState={["focus"]} /></view>
      <view className="w-[200px]"><TextArea label="Notes" size="regular" placeholder="Notes" disabled /></view>
    </view>
  </Preview>
), { group: "Components/Text area", size: [800, 160] });

export const Shortcuts = entry("Keyboard shortcut", () => (
  <view className="flex flex-col gap-3">
    {variants(
      { "Mod+K": "Mod+K", "Mod+Shift+P": "Mod+Shift+P", "Alt+Enter": "Alt+Enter", "Two strokes": "Mod+K Mod+S" },
      { "Caps, macOS": { form: "caps" as const, platform: "mac" as const }, "Text, macOS": { form: "text" as const, platform: "mac" as const }, "Caps, other": { form: "caps" as const, platform: "other" as const }, "Text, other": { form: "text" as const, platform: "other" as const } },
      (sc, p) => <Shortcut shortcut={sc} {...p} />,
      { columnWidth: 130, labelWidth: 110 },
    )}
    <view className="flex flex-row items-center gap-1.5 mt-2">
      <Text>Command palette</Text>
      <Shortcut shortcut="Mod+Shift+P" platform="mac" />
    </view>
  </view>
), { group: "Components/Keyboard shortcut", size: [700, 220] });
