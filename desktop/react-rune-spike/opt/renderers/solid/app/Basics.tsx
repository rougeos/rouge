// app/src/Basics.tsx in Solid: the counter, the text field with derived state, the async list.
import { createMemo, createSignal, For, onMount, Show } from "solid-js";
import { Button, Card, Field } from "./ui";

const FRUITS = ["apple", "apricot", "banana", "cherry", "grape", "kiwi", "lemon", "mango", "orange", "peach", "pear", "plum"];

function Counter() {
  const [count, setCount] = createSignal(0);
  return (
    <Card title="COUNTER">
      <view className="flex items-center gap-3">
        <Button testID="dec" label="−" onPress={() => setCount((c) => c - 1)} />
        <text testID="count" role="status" className="text-xl font-semibold text-ink min-w-24">{`Count: ${count()}`}</text>
        <Button testID="inc" label="+" variant="primary" onPress={() => setCount((c) => c + 1)} />
        {/* The bar's width follows the count on a spring, animated by Rust. */}
        <view className="h-2.5 rounded-full bg-linear-to-r from-violet-500 to-pink-500 spring" style={{ w: 20 + Math.max(0, count()) * 24 }} />
      </view>
    </Card>
  );
}

function Greeting() {
  const [name, setName] = createSignal("");
  // Derived state: a function of the signal, never stored.
  const greeting = () => {
    const trimmed = name().trim();
    return trimmed ? `Hello, ${trimmed}! (${[...trimmed].length} characters)` : "Type a name";
  };
  return (
    <Card title="TEXT FIELD AND DERIVED STATE">
      <Field testID="name" label="Name" placeholder="Your name" value={name()} onChangeText={setName} className="w-80" />
      <text testID="greeting" className="text-sm text-ink">{greeting()}</text>
    </Card>
  );
}

function AsyncList() {
  const [items, setItems] = createSignal<string[] | null>(null);
  const [loading, setLoading] = createSignal(false);
  const [filter, setFilter] = createSignal("");
  const load = () => {
    setLoading(true);
    setItems(null);
    setTimeout(() => { setItems(FRUITS); setLoading(false); }, 600);
  };
  onMount(load);
  const shown = createMemo(() => items()?.filter((f) => f.includes(filter().toLowerCase())) ?? []);
  return (
    <Card title="ASYNC LOAD">
      <view className="flex items-center gap-2">
        <Button testID="load" label={loading() ? "Loading…" : "Reload"} onPress={load} disabled={loading()} />
        <Field testID="filter" placeholder="Filter" value={filter()} onChangeText={setFilter} className="w-40" />
      </view>
      <scroll testID="fruits" role="list" className="h-44 w-80 rounded-lg bg-canvas p-2">
        <Show when={loading()}><text className="text-sm text-muted animate-pulse">Loading…</text></Show>
        <For each={shown()}>{(f) => <text role="listitem" className="text-sm text-ink py-0.5 enter-fade">{f}</text>}</For>
      </scroll>
    </Card>
  );
}

export function Basics() {
  return (
    <view className="flex flex-col gap-4">
      <Counter />
      <view className="flex gap-4">
        <Greeting />
        <AsyncList />
      </view>
    </view>
  );
}
