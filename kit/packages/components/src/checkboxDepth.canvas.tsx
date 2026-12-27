// Checkbox: a slight depth, when checked only (T1870). The owner: "Could the 3d look be mostly when
// checked? Keep the today look for unchecked?" So an unchecked box is today's in every look, and
// only a checked or mixed one stands out. Drawn here only; the library's controls do not change
// before the choice. Colors written out here get a token if they stay.
import { useState, type FC, type ReactNode } from "react";
import { entry } from "@rouge-kit/canvas";
import { tiwi } from "@rouge-kit/style";
import { check } from "@rouge-kit/icons";
import { Checkbox } from "./checkbox.tsx";
import { Column } from "./column.tsx";
import { Icon } from "./icon.tsx";
import { Preview, type ForcedState } from "./preview.tsx";
import { RadioGroup } from "./radioGroup.tsx";
import { Row } from "./row.tsx";
import { useMetrics, wrappingLabelStyle, type ControlSize } from "./scale.ts";
import { Text } from "./text.tsx";
import { usePressable } from "./usePressable.ts";

//
// Types.
//

type Look = "today" | "raised" | "lit" | "keycap" | "edge";
type Depth = Exclude<Look, "today">;
type Kind = "check" | "radio";
type Value = "off" | "on" | "mixed";

//
// Constants.
//

const LOOKS: readonly { readonly look: Look; readonly name: string; readonly note: string }[] = [
  { look: "today", name: "Today", note: "Flat, unchecked and checked." },
  { look: "raised", name: "A · Raised when checked", note: "The toolbar buttons' short shadow under a checked box." },
  { look: "lit", name: "B · Lit when checked", note: "That shadow, and light from above: the accent is a little lighter at the top, darker at the bottom." },
  { look: "keycap", name: "D · Keycap when checked", note: "A crisp 1 pt lip along the bottom, inside the box. A press loses it." },
  { look: "edge", name: "E · Inner edge when checked", note: "A light top edge and a darker bottom one, both inside the box: nothing outside it changes at a click." },
];

const STILLS: readonly { readonly name: string; readonly value: Value; readonly forceState?: ForcedState[]; readonly isDisabled?: boolean }[] = [
  { name: "Unchecked", value: "off" },
  { name: "Unchecked, pressed", value: "off", forceState: ["press"] },
  { name: "Checked", value: "on" },
  { name: "Checked, pressed", value: "on", forceState: ["press"] },
  { name: "Mixed", value: "mixed" },
  { name: "Unchecked, disabled", value: "off", isDisabled: true },
  { name: "Checked, disabled", value: "on", isDisabled: true },
];

const SETTINGS: readonly { readonly title: string; readonly rows: readonly (readonly [string, Value])[] }[] = [
  { title: "Files", rows: [["Show hidden files", "off"], ["Show file extensions", "on"], ["Keep folders on top", "on"], ["Open folders in new windows", "off"]] },
  { title: "Removing", rows: [["Ask before emptying the Trash", "on"], ["Empty the Trash after 30 days", "off"], ["Also remove app data", "mixed"], ["Warn before changing an extension", "on"]] },
];

const VIEWS = ["As icons", "As a list", "As columns"] as const;

//
// Props.
//

interface DepthControlProps {
  readonly look: Look;
  readonly kind: Kind;
  readonly value: Value;
  /** The visible label; without it the control stands alone. */
  readonly label?: string;
  readonly forceState?: ForcedState[];
  readonly isDisabled?: boolean;
  readonly onPick: () => void;
}

interface LookProps {
  readonly look: Look;
}

interface LookColumnProps {
  readonly name: string;
  readonly note?: string;
  readonly children: ReactNode;
}

//
// Style.
//

const Page = tiwi(Column)`
  gap-8
  text-primary
`;

const Block = tiwi(Column)`
  gap-3
`;

const Across = tiwi(Row)`
  gap-6
  items-start
`;

const Heading = tiwi.text`
  text-base
  font-semibold
`;

const Name = tiwi.text`
  text-xs
  font-medium
`;

const Note = tiwi.text`
  text-xs
  text-secondary
  whitespace-normal

  ${{
    reserved: `h-20`,
  }}
`;

const Narrow = tiwi(Column)`
  w-60
  gap-2
`;

const Sheet = tiwi(Column)`
  w-60
  gap-4
  p-4
  rounded-xl
  corner-continuous
  bg-window-content
  border-hairline
  border-line-2
`;

const Group = tiwi(Column)`
  gap-0.5
`;

const Strip = tiwi(Row)`
  gap-3
  items-center
`;

const Button = tiwi(Row)`
  group
  items-start
  disabled:opacity-disabled
`;

const Middle = tiwi(Row)`
  items-center
  shrink-0
`;

const Label = tiwi.text`
  shrink
  min-w-0
  whitespace-normal
`;

// Today's radio button alone still has the room of its empty label: as wide as its circle here, so
// that it stands where the others do.
const Circle = tiwi.view`
  w-3.5
  shrink-0
`;

// An unchecked face is the library's own (checkbox.tsx, radioGroup.tsx), the same in every look.
const Face = tiwi.view`
  flex
  items-center
  justify-center
  shrink-0
  text-on-accent
  focus-visible:ring-2
  ring-focus-ring

  ${{
    shape: {
      box: `
        rounded-box
        corner-continuous
      `,
      circle: `rounded-full`,
    },
    face: {
      off: `
        bg-surface-1
        dark:bg-fill-3
        border
        border-line-2
      `,
      offHeld: `
        bg-fill-3
        dark:bg-fill-4
        border
        border-line-2
      `,
      raisedOn: `
        bg-accent
        shadow-[0_0.5px_1.5px_rgb(0_0_0/0.3)]
        dark:shadow-[inset_0_0.5px_0_rgb(255_255_255/0.25),0_0.5px_1px_rgb(0_0_0/0.4)]
      `,
      raisedOnHeld: `
        bg-accent-active
        shadow-[0_0.5px_1.5px_rgb(0_0_0/0.3)]
        dark:shadow-[inset_0_0.5px_0_rgb(255_255_255/0.2),0_0.5px_1px_rgb(0_0_0/0.4)]
      `,
      litOn: `
        bg-accent
        bg-linear-to-b
        from-[rgb(255_255_255/0.08)]
        to-[rgb(0_0_0/0.06)]
        shadow-[inset_0_0_0_0.5px_rgb(0_0_0/0.1),0_0.5px_1.5px_rgb(0_0_0/0.25)]
        dark:shadow-[inset_0_0.5px_0_rgb(255_255_255/0.3),0_0.5px_1px_rgb(0_0_0/0.4)]
      `,
      litOnHeld: `
        bg-accent-active
        bg-linear-to-b
        from-[rgb(255_255_255/0.08)]
        to-[rgb(0_0_0/0.06)]
        shadow-[inset_0_0_0_0.5px_rgb(0_0_0/0.1)]
        dark:shadow-[inset_0_0.5px_0_rgb(255_255_255/0.12)]
      `,
      keycapOn: `
        bg-accent
        shadow-[inset_0_-1px_0_rgb(0_0_0/0.22)]
        dark:shadow-[inset_0_-1px_0_rgb(0_0_0/0.4),inset_0_0.5px_0_rgb(255_255_255/0.3)]
      `,
      keycapOnHeld: `bg-accent-active`,
      edgeOn: `
        bg-accent
        shadow-[inset_0_1px_0_rgb(255_255_255/0.2),inset_0_-1px_0_rgb(0_0_0/0.18)]
        dark:shadow-[inset_0_1px_0_rgb(255_255_255/0.22),inset_0_-1px_0_rgb(0_0_0/0.3)]
      `,
      edgeOnHeld: `
        bg-accent-active
        shadow-[inset_0_1px_1px_rgb(0_0_0/0.25)]
      `,
    },
  }}
`;

// The mixed state's dash and the radio's dot.
const Mark = tiwi.view`
  shrink-0
  rounded-full
  bg-on-accent
`;

const Plain = tiwi(Block)`
  p-4
  bg-window-content
`;

const Panel = tiwi(Block)`
  p-4
  rounded-xl
  corner-continuous
  bg-surface-3
`;

const Selected = tiwi(Block)`
  p-4
  bg-accent
  text-accent-ink
`;

const Wallpaper = tiwi(Across)`
  p-2
  rounded-xl
  corner-continuous
  bg-linear-to-br
  from-[#3b82f6]
  via-[#a855f7]
  to-[#f59e0b]
`;

const Glass = tiwi(Block)`
  w-56
  p-2
  rounded-lg
  corner-continuous
  bg-material
  backdrop-material
`;

//
// Component.
//

/** A checkbox or radio button in one of the looks. Today's is the library's. */
const DepthControl: FC<DepthControlProps> = props => {
  const { look, kind, value, label, forceState, isDisabled, onPick } = props;
  const [isHeld, setIsHeld] = useState(false);
  const size: ControlSize = "regular";
  const m = useMetrics(size);
  const host = usePressable({
    label: label ?? "Sample",
    role: kind === "check" ? "checkbox" : "radio",
    isDisabled,
    forceState,
    onPress: onPick,
    onTrack: e => setIsHeld(e.phase === "down" || (e.phase === "move" && isHeld)),
  });

  if (look === "today") {
    if (kind === "check") {
      return <Checkbox label={label ?? "Sample"} isChecked={value === "on"} isMixed={value === "mixed"} isDisabled={isDisabled} size={size} forceState={forceState} onChange={onPick}>{label}</Checkbox>;
    }
    const radio = <RadioGroup label="Sample" options={[{ value: "on", label: label ?? "" }]} value={value} isDisabled={isDisabled} size={size} forceOptionState={{ on: forceState?.filter(s => s !== "open") }} onChange={onPick} />;
    return label ? radio : <Circle role="none">{radio}</Circle>;
  }

  const isDown = !isDisabled && (isHeld || !!forceState?.includes("press"));
  const held = isDown ? "Held" : "";
  const glyph = m.box - 2;
  const stroke = (3 * glyph) / 24;
  const dot = Math.round((m.box * 3) / 7 * 2) / 2;

  return (
    <Button style={{ gap: m.gap, size: m.text, lh: m.line }} {...host} forceState={undefined} aria-checked={value === "mixed" ? "mixed" : value === "on"}>
      <Middle style={{ h: m.height }} role="none">
        <Face $shape={kind === "check" ? "box" : "circle"} $face={value === "off" ? `off${held}` : `${look as Depth}On${held}`} style={{ w: m.box, h: m.box }} role="none">
          {value === "mixed" ? <Mark style={{ w: (14 * glyph) / 24 + stroke, h: stroke }} role="none" />
            : value === "off" ? undefined
            : kind === "radio" ? <Mark style={{ w: dot, h: dot }} role="none" />
            : <Icon icon={check} size={glyph} stroke={3} />}
        </Face>
      </Middle>
      {label ? <Label style={wrappingLabelStyle(m)}>{label}</Label> : undefined}
    </Button>
  );
};

const LookColumn: FC<LookColumnProps> = props => {
  const { name, note, children } = props;
  return (
    <Narrow>
      <Name>{name}</Name>
      {note ? <Note $reserved>{note}</Note> : undefined}
      {children}
    </Narrow>
  );
};

/** A settings page to click in: eight boxes and a radio group. */
const DepthSettings: FC<LookProps> = props => {
  const { look } = props;
  const [values, setValues] = useState<Record<string, Value>>(() => Object.fromEntries(SETTINGS.flatMap(group => group.rows)));
  const [view, setView] = useState<string>(VIEWS[1]);
  return (
    <Sheet>
      {SETTINGS.map(group => (
        <Group key={group.title}>
          <Name>{group.title}</Name>
          {group.rows.map(([label]) => <DepthControl key={label} look={look} kind="check" value={values[label]!} label={label} onPick={() => setValues({ ...values, [label]: values[label] === "on" ? "off" : "on" })} />)}
        </Group>
      ))}
      <Group>
        <Name>Show folders</Name>
        {VIEWS.map(name => <DepthControl key={name} look={look} kind="radio" value={view === name ? "on" : "off"} label={name} onPick={() => setView(name)} />)}
      </Group>
    </Sheet>
  );
};

/** The states side by side: the boxes in the order of STILLS, the radio buttons under them. */
const DepthStills: FC<LookProps> = props => {
  const { look } = props;
  return (
    <Column>
      <Strip>
        {STILLS.map(s => <DepthControl key={s.name} look={look} kind="check" value={s.value} forceState={s.forceState} isDisabled={s.isDisabled} onPick={() => {}} />)}
      </Strip>
      <Strip>
        {STILLS.filter(s => s.value !== "mixed").map(s => <DepthControl key={s.name} look={look} kind="radio" value={s.value} forceState={s.forceState} isDisabled={s.isDisabled} onPick={() => {}} />)}
      </Strip>
    </Column>
  );
};

//
// Entries.
//

export const CheckboxDepth = entry("Checkbox: a slight depth (checked only)", () => (
  <Preview>
    <Page>
      <Block>
        <Heading>A settings page, at real size (click, and watch the box as it changes)</Heading>
        <Across>
          {LOOKS.map(({ look, name, note }) => (
            <LookColumn key={look} name={name} note={note}>
              <DepthSettings look={look} />
            </LookColumn>
          ))}
        </Across>
      </Block>

      <Block>
        <Heading>Side by side, in each place</Heading>
        <Note>Boxes, from the left: unchecked, unchecked pressed, checked, checked pressed, mixed, unchecked disabled, checked disabled. Radio buttons under them, in the same order without mixed.</Note>
        <Across>
          {LOOKS.map(({ look, name }) => (
            <LookColumn key={look} name={name}>
              <Plain>
                <Note>Window</Note>
                <DepthStills look={look} />
              </Plain>
              <Panel>
                <Note>Panel</Note>
                <DepthStills look={look} />
              </Panel>
              <Wallpaper>
                <Glass>
                  <Note>Sidebar</Note>
                  <DepthStills look={look} />
                </Glass>
              </Wallpaper>
              <Selected>
                <Text>Selected row</Text>
                <DepthStills look={look} />
              </Selected>
            </LookColumn>
          ))}
        </Across>
      </Block>
    </Page>
  </Preview>
), { group: "Components/Checkbox", size: "content" });
