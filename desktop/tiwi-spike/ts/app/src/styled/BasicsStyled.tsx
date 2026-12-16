// app/src/Basics.tsx rewritten with styled components. Same behaviour, same test ids, same
// rendering; the inline-class version stays in Basics.tsx for comparison.
import { useEffect, useMemo, useState } from "react";
import { tiwi } from "tiwi-rune";
import { Body, Button, Card, Field, Muted } from "./uiStyled";

const FRUITS = ["apple", "apricot", "banana", "cherry", "grape", "kiwi", "lemon", "mango", "orange", "peach", "pear", "plum"];

//
// Style.
//

const Stack = tiwi.view`flex flex-col gap-4`;
const Pair = tiwi.view`flex gap-4`;
const Line = tiwi.view`flex items-center ${{ gap: { sm: "gap-2", md: "gap-3" } }}`;

const Count = tiwi(Body)`text-xl font-semibold min-w-24`;

// The bar's width follows the count on a spring, animated by Rust.
const Bar = tiwi.view`h-2.5 rounded-full bg-linear-to-r from-violet-500 to-pink-500 spring`;

const Fruits = tiwi.scroll`h-44 w-80 rounded-lg bg-canvas p-2`;
const Loading = tiwi(Muted)`animate-pulse`;
const Fruit = tiwi(Body)`py-0.5 enter-fade`;

//
// Components.
//

function Counter() {
  const [count, setCount] = useState(0);
  return (
    <Card title="COUNTER">
      <Line $gap="md">
        <Button testID="dec" label="−" onPress={() => setCount((c) => c - 1)} />
        <Count testID="count" role="status">{`Count: ${count}`}</Count>
        <Button testID="inc" label="+" variant="primary" onPress={() => setCount((c) => c + 1)} />
        <Bar style={{ w: 20 + Math.max(0, count) * 24 }} />
      </Line>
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
      <Body testID="greeting">{greeting}</Body>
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
      <Line $gap="sm">
        <Button testID="load" label={loading ? "Loading…" : "Reload"} onPress={load} disabled={loading} />
        <Field testID="filter" placeholder="Filter" value={filter} onChangeText={setFilter} className="w-40" />
      </Line>
      <Fruits testID="fruits" role="list">
        {loading ? <Loading>Loading…</Loading> : null}
        {shown.map((f) => (
          <Fruit key={f} role="listitem">{f}</Fruit>
        ))}
      </Fruits>
    </Card>
  );
}

export function Basics() {
  return (
    <Stack>
      <Counter />
      <Pair>
        <Greeting />
        <AsyncList />
      </Pair>
    </Stack>
  );
}
