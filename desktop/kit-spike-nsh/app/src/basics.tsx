// Basics: a counter, a text field with derived state, an async load, a list, a 10,000-row list.
import { computed, List, resource, signal, Text, View } from "nsh";
import { Input } from "nsh/base";

// Top-level signals keep their value across hot updates (NSH's rule); the component's own do not.
export const count = signal(0);

function Card(props: { title: string; children?: unknown }) {
  return (
    <View class="gap-2 rounded-2xl bg-white p-4 shadow-md">
      <Text class="text-sm font-semibold text-zinc-500">{props.title}</Text>
      {props.children as never}
    </View>
  );
}

export function Basics() {
  const name = signal("");
  const local = signal(0); // component state, to see what a hot update keeps
  const upper = computed(() => name().toUpperCase());
  const items = signal<string[]>(["first", "second"]);
  const loaded = resource(count, async (n) => {
    await new Promise((r) => setTimeout(r, 400));
    return `loaded for count ${n} at ${new Date().toLocaleTimeString()}`;
  });
  const big = Array.from({ length: 10000 }, (_, i) => ({ id: i, label: `Row ${i + 1}` }));
  return (
    <View class="flex-1 flex-row gap-4 p-4">
      <View class="flex-1 gap-4">
        <Card title="Counter">
          <View class="flex-row items-center gap-3">
            <View role="button" accessibilityLabel="Decrement" testID="dec" onPress={() => count.update((c) => c - 1)} class="rounded-lg bg-zinc-200 px-4 py-2 active:bg-zinc-300">
              <Text>−</Text>
            </View>
            <Text testID="count" class="text-2xl font-bold text-zinc-900">{count()}</Text>
            <View role="button" accessibilityLabel="Increment" testID="inc" onPress={() => count.update((c) => c + 1)} class="rounded-lg bg-indigo-600 px-4 py-2 active:bg-indigo-700">
              <Text class="text-white">+</Text>
            </View>
            <View role="button" accessibilityLabel="Local increment" testID="local-inc" onPress={() => local.update((c) => c + 1)} class="rounded-lg bg-amber-500 px-4 py-2">
              <Text class="text-white">local {local()}</Text>
            </View>
          </View>
          <Text class="text-sm text-zinc-500">{`double: ${count() * 2}, parity: ${count() % 2 === 0 ? "even" : "odd"}`}</Text>
        </Card>
        <Card title="Text field and derived state">
          <Input testID="name" accessibilityLabel="Name" value={name()} onChange={({ value }) => name.set(value)} placeholder="Type here" class="rounded-lg border border-zinc-300 bg-white px-3 py-2" />
          <Text testID="upper">{`Upper: ${upper()} (${[...name()].length} characters)`}</Text>
        </Card>
        <Card title="Async load">
          <Text testID="async">{loaded.loading() ? "loading…" : (loaded() ?? "…")}</Text>
        </Card>
        <Card title="List">
          <View class="flex-row gap-2">
            <View role="button" testID="list-add" onPress={() => items.update((l) => [...l, `item ${l.length + 1}`])} class="rounded-lg bg-zinc-200 px-3 py-1">
              <Text>Add item</Text>
            </View>
          </View>
          <Each of={items()}>{(it) => <Text>• {it()}</Text>}</Each>
        </Card>
      </View>
      <View class="flex-1 rounded-2xl bg-white p-2 shadow-md">
        <Text class="p-2 text-sm font-semibold text-zinc-500">10,000 rows (virtualised List)</Text>
        <List each={big} keyExtractor={(r) => String(r.id)} estimatedItemSize={28} class="flex-1" testID="big-list">
          {(r) => (
            <View class={`px-3 py-1 ${r().id % 2 ? "bg-zinc-50" : ""}`}>
              <Text>{r().label}</Text>
            </View>
          )}
        </List>
      </View>
    </View>
  );
}
