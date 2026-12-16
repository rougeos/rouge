import { useEffect, useState, type ComponentType } from "react";
import { Basics } from "./Basics";
import { Tasks } from "./Tasks";
import { BigList } from "./BigList";
import { Motion } from "./Motion";
import { cn } from "./ui";
import { firstCommit } from "./probe";

const TABS: [string, string, ComponentType][] = [
  ["basics", "Basics", Basics],
  ["tasks", "Tasks", Tasks],
  ["big", "10,000 rows", BigList],
  ["motion", "Motion", Motion],
];

export function App({ initialTab = "basics" }: { initialTab?: string }) {
  const [tab, setTab] = useState(initialTab);
  const Screen = TABS.find((t) => t[0] === tab)?.[2] ?? Basics;
  useEffect(firstCommit, []);
  return (
    <div className="flex flex-col w-full h-full bg-canvas p-4 gap-3 box-border">
      <div role="tablist" className="flex gap-1">
        {TABS.map(([id, label]) => (
          <button
            key={id}
            data-testid={`tab-${id}`}
            role="tab"
            aria-selected={tab === id}
            onClick={() => setTab(id)}
            className={cn("px-3 py-1.5 rounded-lg transition text-sm font-medium text-ink", tab === id ? "bg-accent-soft" : "bg-surface hover:bg-raised")}
          >
            {label}
          </button>
        ))}
      </div>
      <main key={tab} data-testid={`screen-${tab}`} className="flex flex-col grow min-h-0 w-full enter-fade">
        <Screen />
      </main>
    </div>
  );
}
