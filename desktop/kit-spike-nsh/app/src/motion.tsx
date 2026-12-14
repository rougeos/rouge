// The richest motion this spike could build on Linux in the time box, all declarative and run
// natively (no JS per frame): staggered spring entrances, layout animation of a reordered list,
// a card that opens into its detail (shared bounds), a spring sheet, a blur filter transition.
import { createMotion, LayoutAnimation, signal, Text, View } from "nsh";

const colours = ["bg-rose-400", "bg-amber-400", "bg-emerald-400", "bg-sky-400", "bg-violet-400", "bg-fuchsia-400"];
const items = signal([1, 2, 3, 4, 5, 6]);
let next = 7;
const open = signal<number | null>(null);
const sheetUp = signal(false);
const blurred = signal(false);
const spring = { type: "spring", stiffness: 380, damping: 30 } as const;

function Chip(props: { id: number; index: number }) {
  const m = createMotion({ enter: "fadeInUp", delay: Math.min(props.index, 10) * 60, spring: { stiffness: 420, damping: 22 } });
  return (
    <View
      testID={`chip-${props.id}`}
      sharedBounds={`card-${props.id}`}
      sharedTransition={spring}
      onPress={() => open.set(props.id)}
      class={`h-20 w-28 items-center justify-center rounded-2xl shadow-lg ${colours[props.id % colours.length]}`}
      style={m.style}
    >
      <Text class="text-white text-lg font-semibold">{props.id}</Text>
    </View>
  );
}

function Button(props: { id: string; label: string; onPress: () => void }) {
  return (
    <View role="button" testID={props.id} onPress={props.onPress} class="rounded-lg bg-zinc-900 px-3 py-1.5 active:opacity-70">
      <Text class="text-white text-sm">{props.label}</Text>
    </View>
  );
}

export function MotionScreen() {
  const sheet = createMotion({ initial: { translateY: 260 } });
  return (
    <View class="flex-1 gap-4 p-6 overflow-hidden">
      <View class="flex-row gap-2">
        <Button id="m-add" label="Add (spring layout)" onPress={() => { LayoutAnimation.configureNext(LayoutAnimation.Presets.spring); items.set([next++, ...items()]); }} />
        <Button id="m-shuffle" label="Shuffle" onPress={() => { LayoutAnimation.configureNext(LayoutAnimation.Presets.spring); items.set([...items()].sort(() => Math.random() - 0.5)); }} />
        <Button id="m-remove" label="Remove" onPress={() => { LayoutAnimation.easeInEaseOut(); items.set(items().slice(1)); }} />
        <Button id="m-sheet" label="Sheet" onPress={() => { sheetUp.set(!sheetUp()); sheet.play(sheetUp() ? "slideInUp" : "slideOutDown", { spring: { stiffness: 620, damping: 36 } }); }} />
        <Button id="m-blur" label="Blur filter" onPress={() => blurred.set(!blurred())} />
      </View>
      {() =>
        open() === null ? (
          <View class="flex-row flex-wrap gap-3">
            <Each of={items()} key={(i) => i}>{(id, index) => <Chip id={id()} index={index()} />}</Each>
          </View>
        ) : (
          <View
            testID="detail"
            sharedBounds={`card-${open()}`}
            sharedTransition={spring}
            onPress={() => open.set(null)}
            class={`h-72 items-center justify-center rounded-md ${colours[(open() ?? 0) % colours.length]}`}
          >
            <Text class="text-white text-3xl font-bold">Card {open()} (press to close)</Text>
          </View>
        )
      }
      <View
        class="h-24 w-72 items-center justify-center rounded-2xl bg-indigo-500"
        style={{ filter: blurred() ? "blur(8px)" : "blur(0px)", transitionProperty: "filter", transitionDuration: 500 }}
      >
        <Text class="text-white text-lg">Filter blur transition</Text>
      </View>
      <View class="absolute left-6 right-6 bottom-0 h-56 rounded-t-3xl bg-white shadow-2xl p-6" style={sheet.style}>
        <Text class="text-xl font-semibold">A spring sheet</Text>
        <Text class="text-zinc-500">createMotion with a spring: interruptible, keeps its velocity.</Text>
      </View>
    </View>
  );
}
