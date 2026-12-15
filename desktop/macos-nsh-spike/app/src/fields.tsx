// Many fields (added for the macOS proof): DEMO_FIELDS text inputs (default 20), each a real
// AppKit field, next to a label. DEMO_FIELDS=0 keeps the labels and drops the fields, so the
// footprint difference is the cost of the fields alone.
import { Scroll, signal, Text, View } from "nsh";
import { Input } from "nsh/base";

export function Fields() {
  const env = (typeof process !== "undefined" && process.env) || {};
  const n = Number(env.DEMO_FIELDS ?? "20");
  const withFields = n > 0;
  // DEMO_FIELDS_BOXES: how many drawn boxes stand in for the fields when DEMO_FIELDS=0 (default 20).
  const boxes = Number(env.DEMO_FIELDS_BOXES ?? "20");
  const rows = Array.from({ length: withFields ? n : boxes }, (_, i) => ({ i, v: signal(`Field ${i + 1}`) }));
  return (
    <Scroll class="flex-1">
      <View class="gap-2 p-4">
        {rows.map((r) => (
          <View class="flex-row items-center gap-3">
            <Text class="w-24 text-sm text-zinc-500">{`Field ${r.i + 1}`}</Text>
            {withFields ? (
              <Input
                testID={`field-${r.i + 1}`}
                accessibilityLabel={`Field ${r.i + 1}`}
                value={r.v()}
                onChange={({ value }) => r.v.set(value)}
                class="flex-1 rounded-lg border border-zinc-300 bg-white px-3 py-2"
              />
            ) : (
              <View class="flex-1 rounded-lg border border-zinc-300 bg-white px-3 py-2">
                <Text>{r.v()}</Text>
              </View>
            )}
          </View>
        ))}
      </View>
    </Scroll>
  );
}
