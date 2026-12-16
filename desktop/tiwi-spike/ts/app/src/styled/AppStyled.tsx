import { useState, type ComponentType } from "react";
import { Basics } from "../Basics";
import { Tasks } from "../Tasks";
import { BigList } from "../BigList";
import { TextScreen } from "../TextScreen";
import { Motion } from "../Motion";
import { Bench } from "../Bench";
import { cn } from "../cn";
import { Basics as BasicsStyled } from "./BasicsStyled";
import { Tasks as TasksStyled } from "./TasksStyled";

// app/src/App.tsx with one change: RR_STYLED=1 shows the styled-component versions of the Basics
// and Tasks screens under the same tab ids, so the same checks and screenshots run on both.
const STYLED = process.env.RR_STYLED === "1";

const TABS: [string, string, ComponentType][] = [
  ["basics", "Basics", STYLED ? BasicsStyled : Basics],
  ["tasks", "Tasks", STYLED ? TasksStyled : Tasks],
  ["big", "10,000 rows", BigList],
  ["text", "Text", TextScreen],
  ["motion", "Motion", Motion],
  ["bench", "Bench", Bench],
];

export function App({ initialTab = "basics" }: { initialTab?: string }) {
  const [tab, setTab] = useState(initialTab);
  const Screen = TABS.find((t) => t[0] === tab)?.[2] ?? Basics;
  return (
    <view className="flex flex-col w-full h-full bg-canvas p-4 gap-3">
      <view role="tablist" className="flex gap-1">
        {TABS.map(([id, label]) => (
          <view
            key={id}
            testID={`tab-${id}`}
            role="tab"
            aria-label={label}
            aria-checked={tab === id}
            onPress={() => setTab(id)}
            className={cn("px-3 py-1.5 rounded-lg transition", tab === id ? "bg-accent-soft" : "bg-surface hover:bg-raised")}
          >
            <text className="text-sm font-medium text-ink">{label}</text>
          </view>
        ))}
      </view>
      <view key={tab} testID={`screen-${tab}`} className="flex flex-col grow min-h-0 w-full enter-fade">
        <Screen />
      </view>
    </view>
  );
}
