// One knob of the shown entry, as the control its values ask for: a switch for yes or no, segments
// for a short list and a select for a long one, a field for a text or a number. A knob of any other
// kind has none.
import { useState, type FC } from "react";
import { tiwi } from "@rouge-kit/style";
import type { KnobSpec } from "@rouge-kit/canvas";
import { Row, SegmentedControl, Select, Switch, TextInput } from "@rouge-kit/components";

//
// Constants.
//

/** A list is segments while it has at most this many values and letters, else a select. */
const SHORT = { values: 4, letters: 28 };

//
// Props.
//

interface KnobControlProps {
  readonly name: string;
  readonly spec: KnobSpec;
  readonly value: unknown;
  readonly onChange: (value: unknown) => void;
}

//
// Style.
//

const Pair = tiwi(Row)`
  items-center
  gap-2
`;

const Caption = tiwi.text`
  text-sm
  text-secondary
`;

const Field = tiwi(Row)`
  w-40
`;

//
// Component.
//

/** A name or a value as the entry's code writes it, made readable: "yellowRing" is "Yellow ring". */
function readable(text: string): string {
  const spaced = text.replace(/([a-z\d])([A-Z])/g, (_, a: string, b: string) => `${a} ${b.toLowerCase()}`);
  return spaced.charAt(0).toUpperCase() + spaced.slice(1);
}

export const KnobControl: FC<KnobControlProps> = props => {
  const { name, spec, value, onChange } = props;
  // What is typed in a number's field, while it says the value it was typed for ("1." is 1).
  const [draft, setDraft] = useState<{ text: string; of: unknown }>();
  const label = readable(name);
  const testID = `knob-${name}`;

  if (spec.options) {
    const list = spec.options;
    const options = list.map((o, i) => ({ value: String(i), label: typeof o === "string" ? readable(o) : String(o) }));
    const chosen = String(list.indexOf(value));
    const isShort = list.length <= SHORT.values && options.reduce((n, o) => n + o.label.length, 0) <= SHORT.letters;
    const choose = (i: string) => onChange(list[Number(i)]);

    return (
      <Pair role="none">
        <Caption>{label}</Caption>
        {isShort
          ? <SegmentedControl testID={testID} label={label} size="small" options={options} value={chosen} onChange={choose} />
          : <Select testID={testID} label={label} size="small" options={options} value={chosen} onChange={choose} />}
      </Pair>
    );
  }
  if (typeof spec.value === "boolean") {
    return <Switch testID={testID} size="small" isChecked={value === true} onChange={onChange}>{label}</Switch>;
  }
  if (typeof spec.value === "string" || typeof spec.value === "number") {
    const isNumber = typeof spec.value === "number";

    return (
      <Pair role="none">
        <Caption>{label}</Caption>
        <Field role="none">
          <TextInput testID={testID} label={label} size="small" spelling="off"
            value={draft && Object.is(draft.of, value) ? draft.text : String(value)}
            onChange={(text) => {
              const next = !isNumber ? text : text.trim() && Number.isFinite(Number(text)) ? Number(text) : value;
              setDraft({ text, of: next });
              onChange(next);
            }} />
        </Field>
      </Pair>
    );
  }
  return undefined;
};
