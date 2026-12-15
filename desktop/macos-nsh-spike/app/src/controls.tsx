// Controls (added for the macOS accessibility comparison): a heading, a switch, a checkbox, a
// slider, a select, a password field, a multi-line field, a scroll view and a live status line,
// each from nsh/base where it has one, each with a testID, the same kinds as the Rune job's
// Controls and Text tabs.
import { Scroll, signal, Text, View } from "nsh";
import { Checkbox, Input, Select, Slider, Switch } from "nsh/base";

const SIZES = [
  { value: "small", title: "Small" },
  { value: "medium", title: "Medium" },
  { value: "large", title: "Large" },
];

export const controls = {
  on: signal(false),
  checked: signal(false),
  level: signal(40),
  size: signal<string | null>("medium"),
  secret: signal("hunter2"),
  notes: signal("First line\nSecond line"),
  presses: signal(0),
};

export function Controls() {
  const c = controls;
  const rows = Array.from({ length: 30 }, (_, i) => `Scroll row ${i + 1}`);
  return (
    <View class="flex-1 flex-row gap-4 p-4">
      <View class="flex-1 gap-3">
        <Text role="header" accessibilityLevel={1} testID="heading" class="text-2xl font-bold text-zinc-900">
          Controls
        </Text>
        <Switch
          testID="switch"
          accessibilityLabel="Wi-Fi"
          checked={c.on()}
          onChange={({ checked }) => c.on.set(checked)}
          class="flex-row items-center gap-3"
          trackClass="w-11 rounded-full bg-zinc-300 p-0.5 transition-colors checked:bg-indigo-600"
          thumbClass="size-5 rounded-full bg-white shadow-sm transition-transform checked:translate-x-5"
        >
          <Text>Wi-Fi</Text>
        </Switch>
        <Checkbox
          testID="checkbox"
          accessibilityLabel="Remember me"
          checked={c.checked()}
          onChange={({ checked }) => c.checked.set(checked)}
          class="flex-row items-center gap-2"
          indicatorClass="size-5 items-center justify-center rounded-md border-2 border-zinc-400 checked:border-indigo-600 checked:bg-indigo-600"
          indicator={<Text class="text-white">{c.checked() ? "✓" : ""}</Text>}
        >
          <Text>Remember me</Text>
        </Checkbox>
        <Slider
          testID="slider"
          accessibilityLabel="Volume"
          value={c.level()}
          onChange={({ value }) => c.level.set(value as number)}
          class="flex-row items-center gap-2"
          trackClass="h-2 flex-1 px-2 rounded-full bg-zinc-200"
          indicatorClass="h-full"
          rangeClass="-ml-2 rounded-full bg-indigo-600"
          thumbClass="h-4 w-4 rounded-full bg-white shadow"
        >
          <Text class="w-10 text-right">{`${c.level()}`}</Text>
        </Slider>
        <Select
          testID="select"
          items={SIZES}
          value={c.size()}
          onChange={({ value }) => c.size.set(value)}
          accessibilityLabel="Size"
          popupClass="rounded-lg border border-zinc-200 bg-white p-1 shadow-md"
          itemClass="rounded-md px-2 py-1.5 text-sm focus:bg-zinc-100"
          trigger={
            <View class="h-9 w-48 flex-row items-center justify-between rounded-md border border-zinc-300 px-3">
              <Text>{SIZES.find((s) => s.value === c.size())?.title ?? "Pick a size"}</Text>
              <Text>▾</Text>
            </View>
          }
        />
        <View role="button" testID="press-me" accessibilityLabel="Press me" onPress={() => c.presses.update((n) => n + 1)} class="self-start rounded-lg bg-zinc-900 px-4 py-2">
          <Text class="text-white">Press me</Text>
        </View>
        <Input
          testID="password"
          accessibilityLabel="Password"
          masked
          autoComplete="current-password"
          value={c.secret()}
          onChange={({ value }) => c.secret.set(value)}
          placeholder="Password"
          class="rounded-lg border border-zinc-300 bg-white px-3 py-2"
        />
        <Input
          testID="notes"
          accessibilityLabel="Notes"
          multiline
          value={c.notes()}
          onChange={({ value }) => c.notes.set(value)}
          placeholder="Notes"
          class="h-24 rounded-lg border border-zinc-300 bg-white px-3 py-2"
        />
        <Text testID="status" accessibilityLiveRegion="polite">
          {`switch ${c.on() ? "on" : "off"} · checkbox ${c.checked() ? "on" : "off"} · volume ${c.level()} · size ${c.size()} · presses ${c.presses()} · password ${c.secret().length} chars · notes ${c.notes().length} chars`}
        </Text>
      </View>
      <View class="flex-1 rounded-2xl bg-white p-2 shadow-md">
        <Text class="p-2 text-sm font-semibold text-zinc-500">Scroll view, 30 rows</Text>
        <Scroll testID="scroll" class="flex-1">
          <View class="gap-1 p-2">
            <Each of={rows}>{(r) => <Text class="py-1">{r()}</Text>}</Each>
          </View>
        </Scroll>
      </View>
    </View>
  );
}
