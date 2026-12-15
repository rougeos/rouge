// The minimal app for the measurements: a label and a button, as the Linux proof's nsh-min.
import { mount, signal, Text, View } from "nsh";
import { Window } from "nsh/desktop";

const count = signal(0);

mount(() => (
  <Window id="main" title="NSH minimal" defaultSize={{ width: 1000, height: 760 }} restoreBounds={false}>
    <View class="flex-1 items-center justify-center gap-4 bg-white">
      <Text testID="label" class="text-xl">{`Pressed ${count()} times`}</Text>
      <View role="button" testID="press" onPress={() => count.update((c) => c + 1)} class="rounded-lg bg-zinc-900 px-4 py-2">
        <Text class="text-white">Press</Text>
      </View>
    </View>
  </Window>
));
