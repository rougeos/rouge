import { useEffect, useMemo, useState } from "react";
import { tiwi } from "@rouge-kit/style";
import { Button, Card, Column, Field, Row } from "./ui";

const FRUITS = ["apple", "apricot", "banana", "cherry", "grape", "kiwi", "lemon", "mango", "orange", "peach", "pear", "plum"];

const CounterRow = tiwi(Row)`items-center gap-3`;
const CountText = tiwi.text`text-xl font-semibold text-ink min-w-24`;
/** The bar's width follows the count on a spring, animated by Rust. */
const Bar = tiwi.view`h-2.5 rounded-full bg-linear-to-r from-violet-500 to-pink-500 spring`;

function Counter() {
  const [count, setCount] = useState(0);
  return (
    <Card title="COUNTER">
      <CounterRow>
        <Button testID="dec" label="−" onPress={() => setCount((c) => c - 1)} />
        <CountText testID="count" role="status">{`Count: ${count}`}</CountText>
        <Button testID="inc" label="+" variant="primary" onPress={() => setCount((c) => c + 1)} />
        <Bar style={{ w: 20 + Math.max(0, count) * 24 }} />
      </CounterRow>
    </Card>
  );
}

const Body = tiwi.text`text-sm text-ink`;

function Greeting() {
  const [name, setName] = useState("");
  const trimmed = name.trim();
  // Derived state: computed during render, never stored.
  const greeting = trimmed ? `Hello, ${trimmed}! (${[...trimmed].length} characters)` : "Type a name";
  return (
    <Card title="TEXT FIELD AND DERIVED STATE">
      <Field testID="name" label="Name" placeholder="Your name" value={name} onChangeText={setName} className="w-80" />
      <Body testID="greeting">{greeting}</Body>
    </Card>
  );
}

const Toolbar = tiwi(Row)`items-center gap-2`;
const FruitList = tiwi.scroll`h-44 w-80 rounded-lg bg-canvas p-2`;
const Loading = tiwi.text`text-sm text-muted loop-pulse`;
const Fruit = tiwi.text`text-sm text-ink py-0.5 enter-fade`;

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
      <Toolbar>
        <Button testID="load" label={loading ? "Loading…" : "Reload"} onPress={load} disabled={loading} />
        <Field testID="filter" placeholder="Filter" value={filter} onChangeText={setFilter} className="w-40" />
      </Toolbar>
      <FruitList testID="fruits" role="list">
        {loading ? <Loading>Loading…</Loading> : null}
        {shown.map((f) => (
          <Fruit key={f} role="listitem">{f}</Fruit>
        ))}
      </FruitList>
    </Card>
  );
}

const Screen = tiwi(Column)`gap-4`;
const Pair = tiwi(Row)`gap-4`;

export function Basics() {
  return (
    <Screen>
      <Counter />
      <Pair>
        <Greeting />
        <AsyncList />
      </Pair>
    </Screen>
  );
}
