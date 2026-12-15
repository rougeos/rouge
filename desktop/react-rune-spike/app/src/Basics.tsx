import { useEffect, useMemo, useState } from "react";
import { Button, Card, Field } from "./ui";

const FRUITS = ["apple", "apricot", "banana", "cherry", "grape", "kiwi", "lemon", "mango", "orange", "peach", "pear", "plum"];

function Counter() {
  const [count, setCount] = useState(0);
  return (
    <Card title="COUNTER">
      <view className="flex items-center gap-3">
        <Button testID="dec" label="−" onPress={() => setCount((c) => c - 1)} />
        <text testID="count" role="status" className="text-xl font-semibold text-ink min-w-24">{`Count: ${count}`}</text>
        <Button testID="inc" label="+" variant="primary" onPress={() => setCount((c) => c + 1)} />
        {/* The bar's width follows the count on a spring, animated by Rust. */}
        <view className="h-2.5 rounded-full bg-linear-to-r from-violet-500 to-pink-500 spring" style={{ w: 20 + Math.max(0, count) * 24 }} />
      </view>
    </Card>
  );
}

function Greeting() {
  const [name, setName] = useState("");
  const trimmed = name.trim();
  // Derived state: computed during render, never stored.
  const greeting = trimmed ? `Hello, ${trimmed}! (${[...trimmed].length} characters)` : "Type a name";
  return (
    <Card title="TEXT FIELD AND DERIVED STATE">
      <Field testID="name" label="Name" placeholder="Your name" value={name} onChangeText={setName} className="w-80" />
      <text testID="greeting" className="text-sm text-ink">{greeting}</text>
    </Card>
  );
}

function AsyncList() {
  const [items, setItems] = useState<string[] | null>(null);
  const [loading, setLoading] = useState(false);
  const [filter, setFilter] = useState("");
  const load = () => {
    setLoading(true);
    setItems(null);
    setTimeout(() => { setItems(FRUITS); setLoading(false); }, 600);
  };
  useEffect(load, []);
  const shown = useMemo(() => items?.filter((f) => f.includes(filter.toLowerCase())) ?? [], [items, filter]);
  return (
    <Card title="ASYNC LOAD">
      <view className="flex items-center gap-2">
        <Button testID="load" label={loading ? "Loading…" : "Reload"} onPress={load} disabled={loading} />
        <Field testID="filter" placeholder="Filter" value={filter} onChangeText={setFilter} className="w-40" />
      </view>
      <scroll testID="fruits" role="list" className="h-44 w-80 rounded-lg bg-canvas p-2">
        {loading ? <text className="text-sm text-muted animate-pulse">Loading…</text> : null}
        {shown.map((f) => (
          <text key={f} role="listitem" className="text-sm text-ink py-0.5 enter-fade">{f}</text>
        ))}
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
