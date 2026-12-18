// The demo app (kit/README.md): its screens as tabs; the conformance suite drives it.
import { useState, type ComponentType, type FC } from "react";
import { tiwi } from "@rouge-kit/style";
import { Basics } from "./basics";
import { Tasks } from "./tasks";
import { BigList } from "./bigList";
import { BigListTemplate } from "./bigListTemplate";
import { TextScreen } from "./textScreen";
import { Motion } from "./motion";
import { Bench } from "./bench";
import { Column } from "./column";
import { Row } from "./row";


//
// Constants.
//

const TABS: [string, string, ComponentType][] = [
  ["basics", "Basics", Basics],
  ["tasks", "Tasks", Tasks],
  ["big", "10,000 rows", BigList],
  ["template", "Template rows", BigListTemplate],
  ["text", "Text", TextScreen],
  ["motion", "Motion", Motion],
  ["bench", "Bench", Bench],
];

//
// Props.
//

interface AppProps {
  readonly initialTab?: string;
}

//
// Style.
//

const Window = tiwi(Column)`
  w-full
  h-full
  bg-canvas
  p-4
  gap-3
`;

const TabList = tiwi(Row)`
  gap-1
`;

const Tab = tiwi.view`
  px-3
  py-1.5
  rounded-lg
  transition

  ${{
    state: {
      active: "bg-accent-soft",
      idle: "bg-surface",
    },
  }}
`;

const TabLabel = tiwi.text`
  text-sm
  font-medium
  text-ink
`;

const ScreenFrame = tiwi(Column)`
  grow
  min-h-0
  w-full
`;

//
// Component.
//

export const App: FC<AppProps> = props => {
  const { initialTab = "basics" } = props;
  const [tab, setTab] = useState(initialTab);
  const Screen = TABS.find((t) => t[0] === tab)?.[2] ?? Basics;
  return (
    <Window>
      <TabList role="tablist">
        {TABS.map(([id, label]) => (
          <Tab
            key={id}
            testID={`tab-${id}`}
            role="tab"
            aria-label={label}
            aria-checked={tab === id}
            onPress={() => setTab(id)}
            $state={tab === id ? "active" : "idle"}
          >
            <TabLabel>{label}</TabLabel>
          </Tab>
        ))}
      </TabList>
      <ScreenFrame key={tab} testID={`screen-${tab}`}>
        <Screen />
      </ScreenFrame>
    </Window>
  );
};
