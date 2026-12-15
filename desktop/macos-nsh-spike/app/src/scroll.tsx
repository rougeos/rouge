// Bounce scrolling, for the owner to feel by hand (the same content as the Rune job's
// scroll-rune mode): a 1,000-row virtualised list, and a 50-row list nested inside a 40-row list.
import { List, Scroll, Text, View } from "nsh";

export function ScrollScreen() {
  const big = Array.from({ length: 1000 }, (_, i) => ({ id: i, label: `Row ${i + 1}` }));
  const outer = Array.from({ length: 40 }, (_, i) => `Outer row ${i + 1}`);
  const inner = Array.from({ length: 50 }, (_, i) => `Inner row ${i + 1}`);
  return (
    <View class="flex-1 flex-row gap-4 p-4">
      <View class="flex-1 rounded-2xl bg-white p-2 shadow-md">
        <Text class="p-2 text-sm font-semibold text-zinc-500">1,000 rows (virtualised List)</Text>
        <List each={big} keyExtractor={(r) => String(r.id)} estimatedItemSize={28} class="flex-1" testID="scroll-list">
          {(r) => (
            <View class={`px-3 py-1 ${r().id % 2 ? "bg-zinc-50" : ""}`}>
              <Text>{r().label}</Text>
            </View>
          )}
        </List>
      </View>
      <View class="flex-1 rounded-2xl bg-white p-2 shadow-md">
        <Text class="p-2 text-sm font-semibold text-zinc-500">Nested: 50 rows inside 40 rows</Text>
        <Scroll testID="scroll-outer" class="flex-1">
          <View class="gap-1 p-2">
            <Each of={outer.slice(0, 10)}>{(r) => <Text class="py-1">{r()}</Text>}</Each>
            <View class="h-60 rounded-lg border border-zinc-300">
              <Scroll testID="scroll-inner" class="flex-1">
                <View class="gap-1 p-2">
                  <Each of={inner}>{(r) => <Text class="py-1">{r()}</Text>}</Each>
                </View>
              </Scroll>
            </View>
            <Each of={outer.slice(10)}>{(r) => <Text class="py-1">{r()}</Text>}</Each>
          </View>
        </Scroll>
      </View>
    </View>
  );
}
