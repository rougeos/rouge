// Visuals in our own look: rounded corners, large soft shadows, a transition, a continuous
// animation, blur behind a translucent panel.
import { signal, Text, View } from "nsh";

export function Visuals() {
  const on = signal(false);
  const spin = signal(true);
  return (
    <View class="flex-1 gap-6 p-6 bg-linear-to-br from-rose-200 via-sky-100 to-indigo-200">
      <View class="flex-row gap-6">
        <View class="h-40 w-56 items-center justify-center rounded-3xl bg-white shadow-[0_24px_60px_rgba(30,20,60,0.35)]">
          <Text class="text-lg font-semibold">Soft shadow</Text>
        </View>
        <View
          role="button"
          testID="transition"
          accessibilityLabel="Toggle transition"
          onPress={() => on.update((v) => !v)}
          class={`h-40 w-56 items-center justify-center rounded-3xl transition-all duration-500 ease-out ${on() ? "bg-indigo-600 scale-110 rounded-[48px] shadow-2xl" : "bg-white scale-100 shadow-lg"}`}
        >
          <Text class={`text-lg font-semibold transition-colors duration-500 ${on() ? "text-white" : "text-zinc-900"}`}>Press: transition</Text>
        </View>
        <View role="button" testID="spin" accessibilityLabel="Toggle animation" onPress={() => spin.update((v) => !v)} class="h-40 w-56 items-center justify-center rounded-3xl bg-white shadow-lg">
          <View class={`h-16 w-16 rounded-2xl bg-linear-to-tr from-fuchsia-500 to-amber-400 ${spin() ? "animate-spin" : ""}`} />
          <Text class="mt-3 text-sm text-zinc-500">{spin() ? "spinning (press to stop)" : "stopped"}</Text>
        </View>
      </View>
      <View class="h-56 overflow-hidden rounded-3xl">
        <View class="absolute left-6 top-6 h-40 w-40 rounded-full bg-fuchsia-500" />
        <View class="absolute left-48 top-16 h-40 w-40 rounded-full bg-amber-400" />
        <View class="absolute left-96 top-4 h-44 w-44 rounded-full bg-emerald-500" />
        <View testID="glass" class="absolute left-20 top-10 h-36 w-[520px] items-center justify-center rounded-3xl border border-white/50 bg-white/30 backdrop-blur-xl">
          <Text class="text-xl font-semibold text-zinc-900">Translucent panel, backdrop-blur-xl</Text>
        </View>
      </View>
    </View>
  );
}
