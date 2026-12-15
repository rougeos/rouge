// The spike's demo: the same screens as the other framework proofs.
// DEMO_TAB picks the first screen (basics, tasks, text, visuals, motion, controls, scroll, fields).
// macOS proof additions: the controls, scroll and fields screens, and DEMO_SIZE (e.g. 1000x760)
// for the window's size.
import { mount, signal, Text, View } from "nsh";
import { Window } from "nsh/desktop";
import { Basics } from "./src/basics";
import { Tasks } from "./src/tasks";
import { TextScreen } from "./src/text";
import { Visuals } from "./src/visuals";
import { MotionScreen } from "./src/motion";
import { Controls } from "./src/controls";
import { ScrollScreen } from "./src/scroll";
import { Fields } from "./src/fields";

const tabs = ["basics", "tasks", "text", "visuals", "motion", "controls", "scroll", "fields"] as const;
type Tab = (typeof tabs)[number];
const env = (typeof process !== "undefined" && process.env) || {};
const initial = (env.DEMO_TAB as Tab) || "basics";
export const tab = signal<Tab>(tabs.includes(initial) ? initial : "basics");
const [w, h] = (env.DEMO_SIZE || "1000x760").split("x").map(Number);

function App() {
  return (
    <View class="flex-1 bg-zinc-100">
      <View class="flex-row gap-1 border-b border-zinc-200 bg-white px-3 py-2" role="tablist">
        {tabs.map((t) => (
          <View
            role="tab"
            testID={`tab-${t}`}
            accessibilityLabel={t}
            accessibilityState={{ selected: tab() === t }}
            onPress={() => tab.set(t)}
            class={`rounded-lg px-4 py-1.5 ${tab() === t ? "bg-zinc-900" : "hover:bg-zinc-100"}`}
          >
            <Text class={tab() === t ? "text-white" : "text-zinc-700"}>{t[0].toUpperCase() + t.slice(1)}</Text>
          </View>
        ))}
      </View>
      {() => {
        switch (tab()) {
          case "tasks":
            return <Tasks />;
          case "text":
            return <TextScreen />;
          case "visuals":
            return <Visuals />;
          case "motion":
            return <MotionScreen />;
          case "controls":
            return <Controls />;
          case "scroll":
            return <ScrollScreen />;
          case "fields":
            return <Fields />;
          default:
            return <Basics />;
        }
      }}
    </View>
  );
}

mount(() => (
  <Window id="main" title={env.APP_TITLE || "NSH demo"} defaultSize={{ width: w || 1000, height: h || 760 }} restoreBounds={false}>
    {App}
  </Window>
));
