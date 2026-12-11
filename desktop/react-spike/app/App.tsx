import { Counter } from "./Counter.tsx";
import { TextAndList } from "./TextAndList.tsx";
import { Tasks } from "./Tasks.tsx";
import { Bench } from "./Bench.tsx";
import { setUi, useUi } from "./model.ts";

const TABS = [
  ["counter", "Counter"],
  ["list", "Text & list"],
  ["tasks", "Tasks"],
  ["bench", "Bench"],
] as const;
type Tab = (typeof TABS)[number][0];

export function App() {
  const tab = useUi<Tab>("app.tab", "counter");
  return (
    <div className="app">
      <div className="tabbar">
        {TABS.map(([id, label]) => (
          <button key={id} id={`tab-${id}`} role="tab" className={id === tab ? "tab on" : "tab"} onClick={() => setUi("app.tab", id)}>
            {label}
          </button>
        ))}
      </div>
      {tab === "counter" && <Counter />}
      {tab === "list" && <TextAndList />}
      {tab === "tasks" && <Tasks />}
      {tab === "bench" && <Bench />}
    </div>
  );
}
