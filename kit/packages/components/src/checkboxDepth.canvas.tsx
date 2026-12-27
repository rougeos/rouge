// Checkbox: a slight depth (T1870). Today's box beside four looks, for the owner to choose. The
// looks are drawn here only; the library's controls do not change before the choice. Their colors
// are written out: what stays gets a token.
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
import { Switch } from "./switch.tsx";
import { Text } from "./text.tsx";
import { usePressable } from "./usePressable.ts";

//
// Types.
//

type Look = "today" | "raised" | "lit" | "well" | "keycap";
type Depth = Exclude<Look, "today">;
type Kind = "check" | "radio" | "switch";
type Value = "off" | "on" | "mixed";

//
// Constants.
//

const LOOKS: readonly { readonly look: Look; readonly name: string; readonly note: string }[] = [
  { look: "today", name: "Today", note: "Flat, with a gray edge." },
  { look: "raised", name: "A · Raised", note: "The toolbar buttons' short shadow, off and on alike. An off box keeps a faint line: on white the shadow alone loses it." },
  { look: "lit", name: "B · Lit", note: "Raised, and light from above: the accent is a little lighter at the top, darker at the bottom." },
  { look: "well", name: "C · Well and key", note: "Off is an empty well, sunk; on stands up. A press sinks it." },
  { look: "keycap", name: "D · Keycap", note: "A crisp 1 pt lip along the bottom, no blur; a press loses it. The far end: close to the drawn edge turned down for the toolbar." },
];

const STATES: readonly { readonly title: string; readonly forceState?: ForcedState[]; readonly isDisabled?: boolean }[] = [
  { title: "Rest" },
  { title: "Pressed", forceState: ["press"] },
  { title: "Focus", forceState: ["focus"] },
  { title: "Disabled", isDisabled: true },
];

const VALUES: readonly Value[] = ["off", "on", "mixed"];
const SIZES: readonly { readonly size: ControlSize; readonly title: string }[] = [
  { size: "small", title: "Small" },
  { size: "regular", title: "Regular" },
  { size: "large", title: "Large" },
];

const SETTINGS: readonly { readonly title: string; readonly rows: readonly (readonly [string, Value])[] }[] = [
  { title: "Files", rows: [["Show hidden files", "off"], ["Show file extensions", "on"], ["Keep folders on top", "on"], ["Open folders in new windows", "off"]] },
  { title: "Removing", rows: [["Ask before emptying the Trash", "on"], ["Empty the Trash after 30 days", "off"], ["Also remove app data", "mixed"], ["Warn before changing an extension", "on"]] },
];

//
// Props.
//

interface DepthControlProps {
  readonly look: Look;
  readonly kind: Kind;
  readonly initialValue: Value;
  /** The visible label; without it the control stands alone. */
  readonly label?: string;
  readonly size?: ControlSize;
  readonly forceState?: ForcedState[];
  readonly isDisabled?: boolean;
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

// Room under the dialogs for their shadow.
const Places = tiwi(Column)`
  gap-3
  pb-16
`;

const Across = tiwi(Row)`
  gap-6
  items-start
`;

const Line = tiwi(Row)`
  gap-3
  items-center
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
  text-tertiary
  whitespace-normal

  ${{
    reserved: `h-20`,
  }}
`;

const Key = tiwi.text`
  text-xs
  text-secondary
  w-20
  shrink-0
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

// One whole face per look, filled or not, held or not.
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
      raisedOff: `
        bg-white
        dark:bg-[rgb(255_255_255/0.2)]
        shadow-[inset_0_0_0_1px_rgb(0_0_0/0.12),0_0.5px_1.5px_rgb(0_0_0/0.28)]
        dark:shadow-[inset_0_0.5px_0_rgb(255_255_255/0.2),0_0.5px_1px_rgb(0_0_0/0.4)]
      `,
      raisedOffHeld: `
        bg-[#e6e6e6]
        dark:bg-[rgb(255_255_255/0.32)]
        shadow-[inset_0_0_0_1px_rgb(0_0_0/0.12),0_0.5px_1.5px_rgb(0_0_0/0.28)]
        dark:shadow-[inset_0_0.5px_0_rgb(255_255_255/0.2),0_0.5px_1px_rgb(0_0_0/0.4)]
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
      litOff: `
        bg-linear-to-b
        from-white
        to-[#eeeeee]
        dark:bg-[rgb(255_255_255/0.16)]
        dark:from-[rgb(255_255_255/0.12)]
        dark:to-[rgb(255_255_255/0.004)]
        shadow-[inset_0_0_0_1px_rgb(0_0_0/0.12),0_0.5px_1.5px_rgb(0_0_0/0.22)]
        dark:shadow-[inset_0_0.5px_0_rgb(255_255_255/0.18),0_0.5px_1px_rgb(0_0_0/0.4)]
      `,
      litOffHeld: `
        bg-linear-to-b
        from-[#e2e2e2]
        to-[#e9e9e9]
        dark:bg-[rgb(255_255_255/0.3)]
        dark:from-[rgb(255_255_255/0.004)]
        dark:to-[rgb(255_255_255/0.04)]
        shadow-[inset_0_0_0_0.5px_rgb(0_0_0/0.18)]
        dark:shadow-[inset_0_0.5px_0_rgb(255_255_255/0.12)]
      `,
      litOn: `
        bg-accent
        bg-linear-to-b
        from-[rgb(255_255_255/0.08)]
        to-[rgb(0_0_0/0.06)]
        shadow-[inset_0_0_0_0.5px_rgb(120_80_0/0.2),0_0.5px_1.5px_rgb(0_0_0/0.25)]
        dark:shadow-[inset_0_0.5px_0_rgb(255_255_255/0.3),0_0.5px_1px_rgb(0_0_0/0.4)]
      `,
      litOnHeld: `
        bg-accent-active
        bg-linear-to-b
        from-[rgb(255_255_255/0.08)]
        to-[rgb(0_0_0/0.06)]
        shadow-[inset_0_0_0_0.5px_rgb(120_80_0/0.2)]
        dark:shadow-[inset_0_0.5px_0_rgb(255_255_255/0.12)]
      `,
      wellOff: `
        bg-[#e9e9e9]
        dark:bg-[rgb(255_255_255/0.08)]
        shadow-[inset_0_1px_2px_rgb(0_0_0/0.28),inset_0_0_0_0.5px_rgb(0_0_0/0.18)]
        dark:shadow-[inset_0_1px_2px_rgb(0_0_0/0.7),inset_0_0_0_0.5px_rgb(255_255_255/0.3)]
      `,
      wellOffHeld: `
        bg-[#d6d6d6]
        dark:bg-[rgb(255_255_255/0.16)]
        shadow-[inset_0_1px_2px_rgb(0_0_0/0.35),inset_0_0_0_0.5px_rgb(0_0_0/0.22)]
        dark:shadow-[inset_0_1px_2px_rgb(0_0_0/0.8),inset_0_0_0_0.5px_rgb(255_255_255/0.22)]
      `,
      wellOn: `
        bg-accent
        shadow-[0_1px_2px_rgb(0_0_0/0.3)]
        dark:shadow-[inset_0_0.5px_0_rgb(255_255_255/0.3),0_1px_2px_rgb(0_0_0/0.5)]
      `,
      wellOnHeld: `
        bg-accent-active
        shadow-[inset_0_1px_2px_rgb(0_0_0/0.35)]
      `,
      keycapOff: `
        pb-px
        bg-white
        dark:bg-[rgb(255_255_255/0.22)]
        shadow-[inset_0_-1px_0_rgb(0_0_0/0.24),inset_0_0_0_0.5px_rgb(0_0_0/0.22)]
        dark:shadow-[inset_0_-1px_0_rgb(0_0_0/0.65),inset_0_0.5px_0_rgb(255_255_255/0.22)]
      `,
      keycapOffHeld: `
        bg-[#e0e0e0]
        dark:bg-[rgb(255_255_255/0.32)]
        shadow-[inset_0_0_0_0.5px_rgb(0_0_0/0.24)]
        dark:shadow-[inset_0_0_0_0.5px_rgb(0_0_0/0.3)]
      `,
      keycapOn: `
        pb-px
        bg-accent
        shadow-[inset_0_-1px_0_rgb(0_0_0/0.22)]
        dark:shadow-[inset_0_-1px_0_rgb(0_0_0/0.4),inset_0_0.5px_0_rgb(255_255_255/0.3)]
      `,
      keycapOnHeld: `bg-accent-active`,
    },
  }}
`;

// The mixed state's dash and the radio's dot.
const Mark = tiwi.view`
  shrink-0
  rounded-full
  bg-on-accent
`;

const Track = tiwi.view`
  w-[38px]
  h-5
  shrink-0
  rounded-full
  corner-continuous
  focus-visible:ring-2
  ring-focus-ring

  ${{
    face: {
      raisedOff: `
        bg-fill-4
        shadow-[0_0.5px_1.5px_rgb(0_0_0/0.22)]
        dark:shadow-[inset_0_0.5px_0_rgb(255_255_255/0.15),0_0.5px_1px_rgb(0_0_0/0.4)]
      `,
      raisedOn: `
        bg-accent
        shadow-[0_0.5px_1.5px_rgb(0_0_0/0.3)]
        dark:shadow-[inset_0_0.5px_0_rgb(255_255_255/0.25),0_0.5px_1px_rgb(0_0_0/0.4)]
      `,
      litOff: `
        bg-linear-to-b
        from-[#d4d4d4]
        to-[#e0e0e0]
        dark:from-[rgb(255_255_255/0.14)]
        dark:to-[rgb(255_255_255/0.2)]
      `,
      litOn: `
        bg-accent
        bg-linear-to-b
        from-[rgb(255_255_255/0.08)]
        to-[rgb(0_0_0/0.06)]
        shadow-[inset_0_0_0_0.5px_rgb(120_80_0/0.3)]
      `,
      wellOff: `
        bg-[#dedede]
        dark:bg-[rgb(255_255_255/0.08)]
        shadow-[inset_0_1px_2px_rgb(0_0_0/0.28),inset_0_0_0_0.5px_rgb(0_0_0/0.14)]
        dark:shadow-[inset_0_1px_2px_rgb(0_0_0/0.7),inset_0_0_0_0.5px_rgb(255_255_255/0.2)]
      `,
      wellOn: `
        bg-accent
        shadow-[inset_0_1px_2px_rgb(0_0_0/0.28)]
      `,
      keycapOff: `
        bg-fill-4
        shadow-[inset_0_-1px_0_rgb(0_0_0/0.18)]
      `,
      keycapOn: `
        bg-accent
        shadow-[inset_0_-1px_0_rgb(0_0_0/0.22)]
      `,
    },
  }}
`;

const Thumb = tiwi.view`
  absolute
  top-0.5
  inset-s-0.5
  w-[22px]
  h-4
  rounded-full
  corner-continuous

  ${{
    on: `inset-s-3.5`,
    face: {
      raised: `
        bg-knob
        shadow-[0_0.5px_2px_rgb(0_0_0/0.35)]
      `,
      raisedHeld: `
        bg-knob-pressed
        shadow-[0_0.5px_2px_rgb(0_0_0/0.35)]
      `,
      lit: `
        bg-linear-to-b
        from-white
        to-[#eaeaea]
        shadow-[0_0.5px_2px_rgb(0_0_0/0.35)]
      `,
      litHeld: `
        bg-knob-pressed
        shadow-[0_0.5px_1px_rgb(0_0_0/0.3)]
      `,
      well: `
        bg-knob
        shadow-[0_1px_2px_rgb(0_0_0/0.4)]
      `,
      wellHeld: `
        bg-knob-pressed
        shadow-[0_0.5px_1px_rgb(0_0_0/0.3)]
      `,
      keycap: `
        bg-knob
        shadow-[inset_0_-1px_0_rgb(0_0_0/0.2),0_0_0_0.5px_rgb(0_0_0/0.2)]
      `,
      keycapHeld: `
        bg-knob-pressed
        shadow-[0_0_0_0.5px_rgb(0_0_0/0.2)]
      `,
    },
  }}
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

const Modal = tiwi(Column)`
  w-60
  gap-3
  p-4
  rounded-[20px]
  corner-continuous
  bg-surface-1
  dark:bg-surface-2
  border-hairline
  border-line-2
  shadow-dialog
`;

const TableRow = tiwi(Row)`
  px-2
  gap-3
  items-center

  ${{
    look: {
      plain: ``,
      striped: `bg-fill-1`,
      selected: `
        bg-accent
        text-accent-ink
      `,
      unfocused: `bg-fill-2`,
    },
  }}
`;

const Wallpaper = tiwi(Across)`
  p-4
  rounded-xl
  corner-continuous
  bg-linear-to-br
  from-[#3b82f6]
  via-[#a855f7]
  to-[#f59e0b]
`;

const Glass = tiwi(Block)`
  w-44
  p-3
  rounded-lg
  corner-continuous
  bg-material
  backdrop-material
`;

const Field = tiwi.view`
  w-24
  h-6
  rounded-[9px]
  corner-continuous
  border
  border-line-0
  bg-surface-2
`;

//
// Component.
//

/** A checkbox, radio or switch in one of the looks; it can be pressed. Today's is the library's. */
const DepthControl: FC<DepthControlProps> = props => {
  const { look, kind, initialValue, label, size = "regular", forceState, isDisabled } = props;
  const [value, setValue] = useState(initialValue);
  const [isHeld, setIsHeld] = useState(false);
  const m = useMetrics(size);
  const host = usePressable({
    label: label ?? "Sample",
    role: kind === "check" ? "checkbox" : kind,
    isDisabled,
    forceState,
    onPress: () => setValue(kind === "radio" || value !== "on" ? "on" : "off"),
    onTrack: e => setIsHeld(e.phase === "down" || (e.phase === "move" && isHeld)),
  });

  if (look === "today") {
    if (kind === "check") {
      return <Checkbox label={label ?? "Sample"} isChecked={value === "on"} isMixed={value === "mixed"} isDisabled={isDisabled} size={size} forceState={forceState} onChange={isChecked => setValue(isChecked ? "on" : "off")}>{label}</Checkbox>;
    }
    if (kind === "switch") {
      return <Switch label="Sample" isChecked={value === "on"} isDisabled={isDisabled} forceState={forceState} onChange={isChecked => setValue(isChecked ? "on" : "off")} />;
    }
    return <RadioGroup label="Sample" options={[{ value: "on", label: label ?? "" }]} value={value} isDisabled={isDisabled} size={size} forceOptionState={{ on: forceState?.filter(s => s !== "open") }} onChange={() => setValue("on")} />;
  }

  const isDown = !isDisabled && (isHeld || !!forceState?.includes("press"));
  const isFocused = forceState?.includes("focus") ? ["focus" as const] : undefined;
  const filled = value === "off" ? "Off" : "On";
  const glyph = m.box - 2;
  const stroke = (3 * glyph) / 24;
  const dot = Math.round((m.box * 3) / 7 * 2) / 2;

  return (
    <Button style={{ gap: m.gap, size: m.text, lh: m.line }} {...host} forceState={undefined} aria-checked={value === "mixed" ? "mixed" : value === "on"}>
      <Middle style={{ h: m.height }} role="none">
        {kind === "switch" ? (
          <Track $face={`${look as Depth}${filled}`} forceState={isFocused} role="none">
            <Thumb $on={value === "on"} $face={isDown ? `${look as Depth}Held` : (look as Depth)} />
          </Track>
        ) : (
          <Face $shape={kind === "check" ? "box" : "circle"} $face={`${look as Depth}${filled}${isDown ? "Held" : ""}`} style={{ w: m.box, h: m.box }} forceState={isFocused} role="none">
            {value === "mixed" ? <Mark style={{ w: (14 * glyph) / 24 + stroke, h: stroke }} role="none" />
              : value === "off" ? undefined
              : kind === "radio" ? <Mark style={{ w: dot, h: dot }} role="none" />
              : <Icon icon={check} size={glyph} stroke={3} />}
          </Face>
        )}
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

//
// Entries.
//

export const CheckboxDepth = entry("Checkbox: a slight depth (compare)", () => (
  <Preview>
    <Page>
      <Block>
        <Heading>A settings page, at real size (click to try)</Heading>
        <Across>
          {LOOKS.map(({ look, name, note }) => (
            <LookColumn key={look} name={name} note={note}>
              <Sheet>
                {SETTINGS.map(group => (
                  <Group key={group.title}>
                    <Name>{group.title}</Name>
                    {group.rows.map(([label, value]) => <DepthControl key={label} look={look} kind="check" initialValue={value} label={label} />)}
                  </Group>
                ))}
              </Sheet>
            </LookColumn>
          ))}
        </Across>
      </Block>

      <Block>
        <Heading>Every state: off, on, mixed</Heading>
        <Across>
          {LOOKS.map(({ look, name }) => (
            <LookColumn key={look} name={name}>
              {STATES.map(state => (
                <Line key={state.title}>
                  <Key>{state.title}</Key>
                  {VALUES.map(value => <DepthControl key={value} look={look} kind="check" initialValue={value} forceState={state.forceState} isDisabled={state.isDisabled} />)}
                </Line>
              ))}
              {SIZES.map(({ size, title }) => (
                <Line key={size}>
                  <Key>{title}</Key>
                  <DepthControl look={look} kind="check" initialValue="off" size={size} />
                  <DepthControl look={look} kind="check" initialValue="on" size={size} label="Remember" />
                </Line>
              ))}
              <Line>
                <Key>Beside a field</Key>
                <DepthControl look={look} kind="check" initialValue="off" />
                <DepthControl look={look} kind="check" initialValue="off" isDisabled />
                <Field role="none" />
              </Line>
            </LookColumn>
          ))}
        </Across>
        <Note>A window that is not active draws these as an active one does, today and in every option.</Note>
      </Block>

      <Places>
        <Heading>Where it is seen</Heading>
        <Across>
          {LOOKS.map(({ look, name }) => (
            <LookColumn key={look} name={name}>
              <Plain>
                <Note>Window</Note>
                <DepthControl look={look} kind="check" initialValue="off" label="Show hidden files" />
                <DepthControl look={look} kind="check" initialValue="on" label="Keep folders on top" />
              </Plain>
              <Panel>
                <Note>Panel</Note>
                <DepthControl look={look} kind="check" initialValue="off" label="Show hidden files" />
                <DepthControl look={look} kind="check" initialValue="on" label="Keep folders on top" />
              </Panel>
              <Plain>
                <Note>Table: rows, selected, selected without the focus</Note>
                <Column>
                  {(["plain", "striped", "selected", "plain", "unfocused"] as const).map((row, i) => (
                    <TableRow key={i} $look={row}>
                      <DepthControl look={look} kind="check" initialValue="off" />
                      <DepthControl look={look} kind="check" initialValue="on" />
                      <Text>report.txt</Text>
                    </TableRow>
                  ))}
                </Column>
              </Plain>
              <Wallpaper>
                <Glass>
                  <Note>Sidebar</Note>
                  <DepthControl look={look} kind="check" initialValue="off" label="Downloads" />
                  <DepthControl look={look} kind="check" initialValue="on" label="Documents" />
                  <DepthControl look={look} kind="check" initialValue="mixed" label="Pictures" />
                </Glass>
              </Wallpaper>
              <Modal>
                <Name>Replace “Report”?</Name>
                <DepthControl look={look} kind="check" initialValue="off" size="large" label="Do this for all" />
                <DepthControl look={look} kind="check" initialValue="on" size="large" label="Keep the older one too" />
              </Modal>
            </LookColumn>
          ))}
        </Across>
      </Places>

      <Block>
        <Heading>If radio buttons and switches follow</Heading>
        <Across>
          {LOOKS.map(({ look, name }) => (
            <LookColumn key={look} name={name}>
              {STATES.map(state => (
                <Line key={state.title}>
                  <Key>{state.title}</Key>
                  <DepthControl look={look} kind="radio" initialValue="off" forceState={state.forceState} isDisabled={state.isDisabled} />
                  <DepthControl look={look} kind="radio" initialValue="on" forceState={state.forceState} isDisabled={state.isDisabled} />
                  <DepthControl look={look} kind="switch" initialValue="off" forceState={state.forceState} isDisabled={state.isDisabled} />
                  <DepthControl look={look} kind="switch" initialValue="on" forceState={state.forceState} isDisabled={state.isDisabled} />
                </Line>
              ))}
            </LookColumn>
          ))}
        </Across>
      </Block>
    </Page>
  </Preview>
), { group: "Components/Checkbox", size: "content" });
