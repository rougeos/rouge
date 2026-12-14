// A top bar: TSX loaded into an NSH AppView that our own GTK window holds, the window made a
// layer-shell surface anchored to the top edge.
import { mount, signal, Text, View } from "nsh";

const clicks = signal(0);
const now = signal(new Date());
setInterval(() => now.set(new Date()), 1000);

function Bar() {
  return (
    <View class="flex-1 flex-row items-center gap-3 px-4 bg-zinc-900/90">
      <View role="button" testID="panel-menu" onPress={() => clicks.update((c) => c + 1)} class="rounded-full bg-indigo-500 px-3 py-1 active:opacity-70">
        <Text class="text-white text-sm font-semibold">Menu · {clicks()}</Text>
      </View>
      <Text class="flex-1 text-zinc-300 text-sm">NSH AppView in a layer-shell surface</Text>
      <Text testID="panel-clock" class="text-white text-sm tabular-nums">{now().toLocaleTimeString()}</Text>
    </View>
  );
}

mount(Bar);
