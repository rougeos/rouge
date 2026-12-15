// The proof's app: plain React 19 (hooks, keys, memo), rendered by Native Shell.
import { memo, useState } from "react";
import { Switch } from "nsh/base";

function Button(props: { id: string; label: string; onPress: () => void; tone?: string }) {
  return (
    <view role="button" testID={props.id} accessibilityLabel={props.label} onPress={props.onPress}
      class={`rounded-lg px-3 py-2 active:opacity-70 ${props.tone ?? "bg-zinc-200"}`}>
      <text class={props.tone ? "text-white" : "text-zinc-900"}>{props.label}</text>
    </view>
  );
}

function Card(props: { title: string; children?: React.ReactNode }) {
  return (
    <view class="gap-2 rounded-2xl bg-white p-4 shadow-md">
      <text class="text-sm font-semibold text-zinc-500">{props.title}</text>
      {props.children}
    </view>
  );
}

function Counter() {
  const [count, setCount] = useState(0);
  return (
    <Card title="Counter">
      <view class="flex-row items-center gap-3">
        <Button id="dec" label="Decrement" onPress={() => setCount((c) => c - 1)} />
        <text testID="count" class="text-2xl font-bold tabular-nums text-zinc-900">{count}</text>
        <Button id="inc" label="Increment" tone="bg-indigo-600" onPress={() => setCount((c) => c + 1)} />
      </view>
      <text testID="parity" class="text-sm text-zinc-500">{`double: ${count * 2}, ${count % 2 === 0 ? "even" : "odd"}`}</text>
    </Card>
  );
}

function Field() {
  const [name, setName] = useState("");
  return (
    <Card title="Controlled text field">
      <input testID="name" accessibilityLabel="Name" value={name} placeholder="Type here"
        onChange={(e: any) => setName(e?.value ?? e?.text ?? "")}
        class="rounded-lg border border-zinc-300 bg-white px-3 py-2" />
      <text testID="upper">{`Upper: ${name.toUpperCase()} (${[...name].length} characters)`}</text>
    </Card>
  );
}

// Native Shell's own unstyled base controls (Rust components), inside React.
function BaseControls() {
  const [on, setOn] = useState(false);
  return (
    <Card title="Native Shell base components">
      <view class="flex-row items-center gap-3">
        <nsh component={Switch} accessibilityLabel="Wi-Fi" checked={on} onChange={(e: any) => setOn(e?.checked ?? !on)}
          class="h-6 w-11 rounded-full bg-zinc-300 p-0.5 checked:bg-indigo-600"
          thumbClass="h-5 w-5 rounded-full bg-white shadow checked:translate-x-5 transition-transform" />
        <text testID="switch-state">{on ? "Wi-Fi on" : "Wi-Fi off"}</text>
      </view>
    </Card>
  );
}

type Item = { id: number; label: string };
let nextItem = 4;

const Row = memo(function Row({ item, onRemove }: { item: Item; onRemove: (id: number) => void }) {
  return (
    <view testID={`row-${item.id}`} class="flex-row items-center justify-between rounded-md bg-zinc-50 px-3 py-1">
      <text testID={`row-${item.id}-label`}>{item.label}</text>
      <Button id={`remove-${item.id}`} label={`Remove ${item.id}`} onPress={() => onRemove(item.id)} />
    </view>
  );
});

function KeyedList() {
  const [items, setItems] = useState<Item[]>([1, 2, 3].map((id) => ({ id, label: `Item ${id}` })));
  const remove = (id: number) => setItems((l) => l.filter((i) => i.id !== id));
  return (
    <Card title="Keyed list">
      <view class="flex-row flex-wrap gap-2">
        <Button id="list-add" label="Add" onPress={() => setItems((l) => [...l, { id: nextItem, label: `Item ${nextItem++}` }])} />
        <Button id="list-reverse" label="Reverse" onPress={() => setItems((l) => [...l].reverse())} />
        <Button id="list-rotate" label="Rotate" onPress={() => setItems((l) => (l.length ? [...l.slice(1), l[0]] : l))} />
        <Button id="list-change" label="Change first" onPress={() => setItems((l) => l.map((it, i) => (i === 0 ? { ...it, label: `${it.label}!` } : it)))} />
      </view>
      <view testID="list" class="gap-1">
        {items.map((it) => <Row key={it.id} item={it} onRemove={remove} />)}
      </view>
    </Card>
  );
}

// ------------------------------------------------------------------ 1,000-row list (measurement)

const BigRow = memo(function BigRow({ item }: { item: Item }) {
  return (
    <view class="flex-row px-3 py-1">
      <text>{item.label}</text>
    </view>
  );
});

function BigList() {
  const [rows, setRows] = useState<Item[]>(() => Array.from({ length: 1000 }, (_, i) => ({ id: i, label: `Row ${i}` })));
  return (
    <view class="flex-1 gap-2">
      <view class="flex-row gap-2">
        <Button id="big-change" label="Change row 500" onPress={() => setRows((r) => r.map((x, i) => (i === 500 ? { ...x, label: `${x.label}*` } : x)))} />
      </view>
      <scroll class="flex-1" testID="big-scroll">
        {rows.map((r) => <BigRow key={r.id} item={r} />)}
      </scroll>
    </view>
  );
}

// ------------------------------------------------------------------ 10,000 rows, Native Shell's virtualised list

function VirtualRow({ item }: { item: Item }) {
  return (
    <view class={`flex-row px-3 py-1 ${item.id % 2 ? "bg-zinc-50" : "bg-white"}`}>
      <text>{item.label}</text>
    </view>
  );
}

function Virtual() {
  const [rows, setRows] = useState<Item[]>(() => Array.from({ length: 10000 }, (_, i) => ({ id: i, label: `Virtual row ${i}` })));
  return (
    <view class="flex-1 gap-2">
      <Button id="virtual-change" label="Change row 5" onPress={() => setRows((r) => r.map((x, i) => (i === 5 ? { ...x, label: `${x.label}*` } : x)))} />
      <nshlist testID="virtual" class="flex-1 rounded-xl bg-white" data={rows} estimatedItemSize={28}
        keyExtractor={(r: Item) => String(r.id)} renderItem={(r: Item) => <VirtualRow item={r} />} />
    </view>
  );
}

// ------------------------------------------------------------------ tabs

const TABS = ["Basics", "List", "Big", "Virtual"] as const;

export function App() {
  const [tab, setTab] = useState<(typeof TABS)[number]>("Basics");
  return (
    <view class="flex-1 gap-4 bg-zinc-100 p-4">
      <view role="tablist" class="flex-row gap-2">
        {TABS.map((t) => (
          <view key={t} role="tab" testID={`tab-${t}`} accessibilityLabel={`Tab ${t}`} onPress={() => setTab(t)}
            class={`rounded-full px-4 py-1 ${t === tab ? "bg-zinc-900" : "bg-white"}`}>
            <text class={t === tab ? "text-white" : "text-zinc-700"}>{t}</text>
          </view>
        ))}
      </view>
      {tab === "Basics" && (
        <view testID="basics" class="gap-4">
          <Counter />
          <Field />
          <BaseControls />
        </view>
      )}
      {tab === "List" && <KeyedList />}
      {tab === "Big" && <BigList />}
      {tab === "Virtual" && <Virtual />}
    </view>
  );
}
