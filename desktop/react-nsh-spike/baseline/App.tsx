// The same screens in Native Shell's own TSX with signals: the baseline React is measured against.
import { mount, Scroll, signal, Text, View } from "nsh";
import { Input } from "nsh/base";

type Item = { id: number; label: string };

function Button(props: { id: string; label: string; onPress: () => void; tone?: string }) {
  return (
    <View role="button" testID={props.id} accessibilityLabel={props.label} onPress={props.onPress}
      class={`rounded-lg px-3 py-2 active:opacity-70 ${props.tone ?? "bg-zinc-200"}`}>
      <Text class={props.tone ? "text-white" : "text-zinc-900"}>{props.label}</Text>
    </View>
  );
}

function Basics() {
  const count = signal(0);
  const name = signal("");
  return (
    <View testID="basics" class="gap-4">
      <View class="gap-2 rounded-2xl bg-white p-4 shadow-md">
        <Text class="text-sm font-semibold text-zinc-500">Counter</Text>
        <View class="flex-row items-center gap-3">
          <Button id="dec" label="Decrement" onPress={() => count.update((c) => c - 1)} />
          <Text testID="count" class="text-2xl font-bold tabular-nums text-zinc-900">{count()}</Text>
          <Button id="inc" label="Increment" tone="bg-indigo-600" onPress={() => count.update((c) => c + 1)} />
        </View>
        <Text class="text-sm text-zinc-500">{`double: ${count() * 2}, ${count() % 2 === 0 ? "even" : "odd"}`}</Text>
      </View>
      <View class="gap-2 rounded-2xl bg-white p-4 shadow-md">
        <Text class="text-sm font-semibold text-zinc-500">Controlled text field</Text>
        <Input testID="name" accessibilityLabel="Name" value={name()} placeholder="Type here"
          onChange={(e: any) => name.set(e.value)} class="rounded-lg border border-zinc-300 bg-white px-3 py-2" />
        <Text testID="upper">{`Upper: ${name().toUpperCase()} (${[...name()].length} characters)`}</Text>
      </View>
    </View>
  );
}

function Big() {
  // Immutable rows, as the React version keeps them: a change replaces one row object.
  const rows = signal<Item[]>(Array.from({ length: 1000 }, (_, i) => ({ id: i, label: `Row ${i}` })));
  return (
    <View class="flex-1 gap-2">
      <View class="flex-row gap-2">
        <Button id="big-change" label="Change row 500" onPress={() => rows.update((r) => r.map((x, i) => (i === 500 ? { ...x, label: `${x.label}*` } : x)))} />
      </View>
      <Scroll class="flex-1" testID="big-scroll">
        <Each of={rows()} key={(r: Item) => r.id}>{(r: () => Item) => (
          <View class="flex-row px-3 py-1"><Text>{r().label}</Text></View>
        )}</Each>
      </Scroll>
    </View>
  );
}

const TABS = ["Basics", "Big"] as const;

function App() {
  const tab = signal<(typeof TABS)[number]>("Basics");
  return (
    <View class="flex-1 gap-4 bg-zinc-100 p-4">
      <View role="tablist" class="flex-row gap-2">
        {TABS.map((t) => (
          <View role="tab" testID={`tab-${t}`} accessibilityLabel={`Tab ${t}`} onPress={() => tab.set(t)}
            class={tab() === t ? "rounded-full px-4 py-1 bg-zinc-900" : "rounded-full px-4 py-1 bg-white"}>
            <Text class={tab() === t ? "text-white" : "text-zinc-700"}>{t}</Text>
          </View>
        ))}
      </View>
      {() => (tab() === "Basics" ? <Basics /> : <Big />)}
    </View>
  );
}

mount(App);
