// The blur fade (T283): what appears or leaves blurs as it fades, fully blurred when invisible and
// sharp when whole, on the fade's own curve (the owner, 2026-12-21: "It should blur fade and not
// just fade. That will be the case for many animations, so let's make sure we support that.").
// A text, an icon, a panel and a list's row appear and leave in turn, every 1.6 s; the knobs
// compare it with a plain fade and change its radius and its duration.
import { useEffect, useState, type FC, type ReactNode } from "react";
import { entry, isSnapshot, knob, setKnobs, useKnobs } from "@rouge-kit/canvas";
import { tiwi } from "@rouge-kit/style";
import { Button, Column, Icon, Row, SegmentedControl, Slider } from "@rouge-kit/components";
import { bellCheck } from "@rouge-kit/icons";

//
// Types.
//

// A variant of `Appearing`: by size, none, or a radius in points.
type Radius = "bySize" | "none" | `pt${Exclude<(typeof RADII)[number], "bySize">}`;

type Duration = (typeof DURATIONS)[number]["value"];

type Trail = (typeof TRAILS)[number]["value"];

//
// Constants.
//

const CYCLE_MS = 1600;

// The radii the radius knob steps through: by the element's size (the default), then points.
const RADII = ["bySize", 1, 2, 3, 4, 6, 8, 12] as const;

const FADES = [
  { value: "blur", label: "Blur fade" },
  { value: "plain", label: "Plain fade" },
] as const;

const DURATIONS = [
  { value: "default", label: "150 / 120 ms" },
  { value: "ms300", label: "300 ms" },
  { value: "ms600", label: "600 ms" },
  { value: "ms1000", label: "1 s" },
] as const;

// How the blur trails the fade: the blur is the radius × (1 − the fade's progress)^n.
const TRAILS = [
  { value: "t1", label: "In step" },
  { value: "t2", label: "2" },
  { value: "t3", label: "3" },
  { value: "t4", label: "4" },
] as const;

const ROWS = ["Inbox", "Drafts", "Sent"] as const;

//
// Props.
//

interface ItemProps {
  readonly name: string;
  readonly radius: Radius;
  readonly duration: Duration;
  readonly trail: Trail;
  readonly isShown: boolean;
  readonly testID: string;
  readonly children: ReactNode;
}

//
// Style.
//

const Page = tiwi(Column)`
  gap-6
  p-2
`;

const Note = tiwi.text`
  text-xs
  text-secondary
  whitespace-normal
  w-[720px]
`;

const Knobs = tiwi(Row)`
  items-center
  gap-6
`;

const Knob = tiwi(Column)`
  gap-1
`;

const RadiusKnob = tiwi(Column)`
  gap-1
  w-[220px]
`;

const Caption = tiwi.text`
  text-xs
  text-secondary
`;

const Items = tiwi(Row)`
  items-start
  gap-10
`;

const Cell = tiwi(Column)`
  gap-2
`;

// Where an item appears: it keeps its place when the item is gone, so nothing around it moves.
const Place = tiwi(Row)`
  items-start
  justify-start

  ${{
    size: {
      small: `
        w-[120px]
        h-[72px]
      `,
      panel: `
        w-[300px]
        h-[232px]
      `,
      list: `
        w-[200px]
        h-[140px]
      `,
    },
  }}
`;

// The element that appears and leaves: a fade, with the blur and the duration the knobs give.
const Appearing = tiwi(Column)`
  enter-fade
  exit-fade

  ${{
    blur: {
      none: `blur-fade-none`,
      bySize: `blur-fade`,
      pt1: `blur-fade-1`,
      pt2: `blur-fade-2`,
      pt3: `blur-fade-3`,
      pt4: `blur-fade-4`,
      pt6: `blur-fade-6`,
      pt8: `blur-fade-8`,
      pt12: `blur-fade-12`,
    },
    trail: {
      t1: `blur-trail-1`,
      t2: `blur-trail-2`,
      t3: `blur-trail-3`,
      t4: `blur-trail-4`,
    },
    duration: {
      default: ``,
      ms300: `
        duration-300
        ease-out
      `,
      ms600: `
        duration-600
        ease-out
      `,
      ms1000: `
        duration-1000
        ease-out
      `,
    },
  }}
`;

const Word = tiwi.text`
  text-xl
  font-semibold
  text-primary
`;

const Panel = tiwi(Column)`
  w-[300px]
  h-[200px]
  p-4
  gap-2
  rounded-xl
  bg-surface-1
  shadow-menu
`;

const PanelTitle = tiwi.text`
  text-sm
  font-semibold
  text-primary
`;

const PanelText = tiwi.text`
  text-sm
  text-secondary
  whitespace-normal
`;

const List = tiwi(Column)`
  w-[200px]
`;

const ListRow = tiwi(Row)`
  items-center
  h-8
  px-3
  rounded-md
  bg-fill-1
`;

const RowName = tiwi.text`
  text-sm
  text-primary
`;

//
// Component.
//

const Item: FC<ItemProps> = props => {
  const { name, radius, duration, trail, isShown, testID, children } = props;

  return (
    <Cell>
      <Caption>{name}</Caption>
      {isShown && <Appearing $blur={radius} $duration={duration} $trail={trail} testID={testID}>{children}</Appearing>}
    </Cell>
  );
};

const BlurFadePage: FC = () => {
  const k = useKnobs({
    fade: knob<"blur" | "plain">("blur", ["blur", "plain"]),
    radius: knob<number>(0),
    duration: knob<Duration>("default", DURATIONS.map((d) => d.value)),
    trail: knob<Trail>("t1", TRAILS.map((t) => t.value)),
    cycle: knob<"on" | "off">("on", ["on", "off"]),
  });
  const radius = RADII[Math.round(k.radius)] ?? "bySize";
  const blur: Radius = k.fade === "plain" ? "none" : typeof radius === "number" ? `pt${radius}` : radius;
  // A picture shows everything at rest, shown.
  const [isShown, setShown] = useState(true);

  useEffect(() => {
    if (k.cycle !== "on" || isSnapshot()) {
      return undefined;
    }
    const timer = setInterval(() => setShown((s) => !s), CYCLE_MS);
    return () => clearInterval(timer);
  }, [k.cycle]);

  return (
    <Page>
      <Note>What to look at: each item blurs as it fades out and sharpens as it fades in, on the fade's own curve, so it is never seen sharp and half transparent. By size, the radius is an eighth of the element's smaller side, at least 2 points and at most 12: the word and the icon blur by 2 to 3, the row by 4, the panel by 12. Proposals to judge: that rule, and the blur fade as the fade wherever something appears or leaves. With reduced motion nothing blurs: the fade stays. Blur trail: the blur is the radius × (1 − the fade's progress)^n; in step (n = 1) is the default, and the animated number and CrossFade use 3 (an eighth of the radius at half opacity).</Note>
      <Knobs>
        <Knob>
          <Caption>Fade</Caption>
          <SegmentedControl label="Fade" options={[...FADES]} value={k.fade} size="small" testID="bf-fade" onChange={(v) => setKnobs({ fade: v })} />
        </Knob>
        <RadiusKnob>
          <Caption>{`Blur radius: ${radius === "bySize" ? "by size" : `${radius} pt`}`}</Caption>
          <Slider label="Blur radius" value={k.radius} min={0} max={RADII.length - 1} step={1} size="small" isDisabled={k.fade === "plain"} testID="bf-radius" onChange={(v) => setKnobs({ radius: v })} />
        </RadiusKnob>
        <Knob>
          <Caption>Duration</Caption>
          <SegmentedControl label="Duration" options={[...DURATIONS]} value={k.duration} size="small" testID="bf-duration" onChange={(v) => setKnobs({ duration: v })} />
        </Knob>
        <Knob>
          <Caption>Blur trail</Caption>
          <SegmentedControl label="Blur trail" options={[...TRAILS]} value={k.trail} size="small" isDisabled={k.fade === "plain"} testID="bf-trail" onChange={(v) => setKnobs({ trail: v })} />
        </Knob>
        <Knob>
          <Caption>Every 1.6 s</Caption>
          <Button testID="bf-toggle" onPress={() => { setKnobs({ cycle: "off" }); setShown((s) => !s); }}>{isShown ? "Hide" : "Show"}</Button>
        </Knob>
      </Knobs>
      <Items>
        <Place $size="small">
          <Item name="A text" radius={blur} duration={k.duration} trail={k.trail} isShown={isShown} testID="bf-text">
            <Word>Saved</Word>
          </Item>
        </Place>
        <Place $size="small">
          <Item name="An icon" radius={blur} duration={k.duration} trail={k.trail} isShown={isShown} testID="bf-icon">
            <Icon icon={bellCheck} size={24} label="Done" />
          </Item>
        </Place>
        <Place $size="list">
          <Cell>
            <Caption>A list's last row</Caption>
            <List>
              {ROWS.map((name, i) => (i !== ROWS.length - 1 || isShown) && (
                <Appearing key={name} $blur={blur} $duration={k.duration} testID={i === ROWS.length - 1 ? "bf-row" : undefined}>
                  <ListRow>
                    <RowName>{name}</RowName>
                  </ListRow>
                </Appearing>
              ))}
            </List>
          </Cell>
        </Place>
        <Place $size="panel">
          <Item name="A 300 pt panel" radius={blur} duration={k.duration} trail={k.trail} isShown={isShown} testID="bf-panel">
            <Panel>
              <PanelTitle>Share</PanelTitle>
              <PanelText>A panel 300 points wide and 200 high: by size it blurs by 12 points, the most a blur fade takes.</PanelText>
            </Panel>
          </Item>
        </Place>
      </Items>
    </Page>
  );
};

//
// Entries.
//

export const BlurFade = entry("Blur fade", () => <BlurFadePage />, { group: "Foundations/Motion", size: "content" });
