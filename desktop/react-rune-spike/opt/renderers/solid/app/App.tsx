// app/src/App.tsx in Solid. The tab bar is the same; Basics, Tasks and Bench are ported, the
// other three tabs (10,000 rows, Text, Motion) show a placeholder.
import { createSignal, For, Show, type JSX } from "solid-js";
import { Basics } from "./Basics";
import { Tasks } from "./Tasks";
import { Bench } from "./Bench";
import { cn } from "../../../../app/src/cn";

const NotPorted = () => <text className="text-sm text-muted">Not ported to the Solid proof.</text>;

const TABS: [string, string, () => JSX.Element][] = [
  ["basics", "Basics", Basics],
  ["tasks", "Tasks", Tasks],
  ["big", "10,000 rows", NotPorted],
  ["text", "Text", NotPorted],
  ["motion", "Motion", NotPorted],
  ["bench", "Bench", Bench],
];

export function App(props: { initialTab?: string }) {
  const [tab, setTab] = createSignal(props.initialTab ?? "basics");
  const screen = (id: string) => (TABS.find((t) => t[0] === id)?.[2] ?? Basics)();
  return (
    <view className="flex flex-col w-full h-full bg-canvas p-4 gap-3">
      <view role="tablist" className="flex gap-1">
        <For each={TABS}>{([id, label]) => (
          <view
            testID={`tab-${id}`}
            role="tab"
            aria-label={label}
            aria-checked={tab() === id}
            onPress={() => setTab(id)}
            className={cn("px-3 py-1.5 rounded-lg transition", tab() === id ? "bg-accent-soft" : "bg-surface hover:bg-raised")}
          >
            <text className="text-sm font-medium text-ink">{label}</text>
          </view>
        )}</For>
      </view>
      {/* keyed: a new tab is a new screen subtree, as React's key={tab} */}
      <Show when={tab()} keyed>{(t) => (
        <view testID={`screen-${t}`} className="flex flex-col grow min-h-0 w-full enter-fade">
          {screen(t)}
        </view>
      )}</Show>
    </view>
  );
}
