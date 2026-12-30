// The shown entry's own controls (its `useKnobs`), in a row under the toolbar of the canvas and of
// the focused canvas; nothing for an entry without any. It is the canvas's, outside the stage: no
// picture of the entry has it. What it sets and what `kit-canvas knobs` sets are one store.
import type { FC } from "react";
import { tiwi } from "@rouge-kit/style";
import { setKnobs, useKnobList } from "@rouge-kit/canvas";
import { Button, Column, Row } from "@rouge-kit/components";
import { Tr } from "@rouge-kit/intl";
import { KnobControl } from "./knobControl.tsx";

//
// Style.
//

// Many knobs take a few lines; past that the row scrolls, and the stage keeps its room.
const Layout = tiwi.scroll`
  shrink-0
  max-h-32
  bg-surface-1
`;

const Controls = tiwi(Row)`
  flex-wrap
  items-center
  gap-x-4
  gap-y-2
  px-4
  py-2
`;

const Line = tiwi.view`
  h-[0.5px]
  bg-line-1
`;

//
// Component.
//

export const KnobRow: FC = () => {
  const { schema, values } = useKnobList();
  const names = Object.keys(schema);
  const isChanged = names.some((n) => n in values && !Object.is(values[n], schema[n]!.value));

  if (!names.length) return undefined;
  return (
    <Column role="none">
      <Layout testID="knobs">
        <Controls role="none">
          {names.map((n) => (
            <KnobControl key={n} name={n} spec={schema[n]!} value={n in values ? values[n] : schema[n]!.value}
              onChange={(v) => setKnobs({ [n]: v })} />
          ))}
          {isChanged ? (
            <Button testID="knobs-reset" size="small" onPress={() => setKnobs({}, true)}><Tr>Reset</Tr></Button>
          ) : undefined}
        </Controls>
      </Layout>
      <Line role="none" />
    </Column>
  );
};
