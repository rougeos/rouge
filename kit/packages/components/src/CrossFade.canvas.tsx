// The blur cross-fade (T318): a title, a status line, an icon and an element of another size that
// change in place, on a button and on a timer; a flood of changes; alignment in a wider box; a
// stand-in for reduced motion; and the middle of a change held still. Knobs for the fade, the
// blur's radius, the duration, how the box takes a new size and what a change during a fade does.
import { useEffect, useRef, useState, type FC } from "react";
import { entry, isSnapshot, knob, setKnobs, useKnobs } from "@rouge-kit/canvas";
import { tiwi } from "@rouge-kit/style";
import { bell, bellOff, cloud, cloudCheck, moon, sun, wifi, wifiOff } from "@rouge-kit/icons";
import { Button } from "./button.tsx";
import { Column } from "./column.tsx";
import { CrossFade, type CrossFadeProps } from "./crossFade.tsx";
import { Icon } from "./icon.tsx";
import { Row } from "./row.tsx";
import { SegmentedControl } from "./segmentedControl.tsx";
import { Slider } from "./slider.tsx";

//
// Types.
//

interface Settings {
  readonly duration: NonNullable<CrossFadeProps["duration"]>;
  readonly blurFade: NonNullable<CrossFadeProps["blurFade"]>;
  readonly resize: NonNullable<CrossFadeProps["resize"]>;
  readonly whileChanging: NonNullable<CrossFadeProps["whileChanging"]>;
  readonly youngMs: number;
}

//
// Constants.
//

const TITLES = ["Morning Light", "A Long Way Down the Coast Road", "Static", "Halfway Home", "Night Drive (Live at the Old Hall)"] as const;

const STATUSES = ["Syncing…", "Up to date", "Offline: changes are kept on this computer", "Synced 3 minutes ago"] as const;

const ICONS = [
  { name: "wifi", icon: wifi },
  { name: "wifi-off", icon: wifiOff },
  { name: "cloud", icon: cloud },
  { name: "cloud-check", icon: cloudCheck },
  { name: "bell", icon: bell },
  { name: "bell-off", icon: bellOff },
  { name: "sun", icon: sun },
  { name: "moon", icon: moon },
] as const;

// The radii the blur knob steps through: by the content's size (the default), then points.
const RADII = ["bySize", 1, 2, 3, 4, 6, 8, 12] as const;

const FADES = [
  { value: "blur", label: "Blur fade" },
  { value: "plain", label: "Plain fade" },
] as const;

const DURATIONS = [
  { value: "200", label: "0.2 s" },
  { value: "250", label: "0.25 s" },
  { value: "300", label: "0.3 s" },
] as const;

const RESIZES = [
  { value: "animated", label: "Animated" },
  { value: "instant", label: "Instant" },
] as const;

const WHILE_CHANGING = [
  { value: "wait", label: "Held" },
  { value: "interrupt", label: "At once" },
  { value: "replace", label: "At once, replacing a young arrival" },
] as const;

const TIMERS = [
  { value: "on", label: "On" },
  { value: "off", label: "Off" },
] as const;

// How long a flood of changes runs.
const FLOOD_MS = 2000;

//
// Props.
//

interface DemoProps {
  readonly settings: Settings;
  readonly isTimed: boolean;
}

interface HalfWayProps {
  /** The blur at half way, in points: half the radius, as main draws it (radius × (1 − opacity)). */
  readonly blur: number;
  readonly from: string;
  readonly to: string;
}

//
// Style.
//

const Page = tiwi(Column)`
  gap-8
  p-2
`;

const Notes = tiwi(Column)`
  gap-2
`;

const Note = tiwi.text`
  text-xs
  text-secondary
  whitespace-normal
  w-[760px]
`;

const Knobs = tiwi(Row)`
  items-end
  flex-wrap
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
  text-tertiary
`;

const Demos = tiwi(Column)`
  gap-10
`;

const DemoRow = tiwi(Row)`
  items-start
  gap-10
`;

const Demo = tiwi(Column)`
  gap-3
  w-[340px]
`;

const DemoCaption = tiwi.text`
  text-xs
  text-tertiary
  whitespace-normal
`;

const Title = tiwi(Row)`
  items-center
  h-6
  text-lg
  font-semibold
  text-primary
`;

const StatusLine = tiwi(Row)`
  items-center
  gap-1.5
  h-5
  text-sm
  text-secondary
`;

const StatusLabel = tiwi.text`
  text-sm
  text-tertiary
`;

const StatusMore = tiwi.text`
  text-sm
  text-accent
`;

const IconLine = tiwi(Row)`
  items-center
  gap-2
  h-6
  text-sm
  text-primary
`;

const Stack = tiwi(Column)`
  items-start
  gap-2
`;

const Beside = tiwi(Row)`
  items-center
  gap-2
`;

const Neighbor = tiwi.text`
  text-xs
  text-tertiary
`;

const Pill = tiwi(Row)`
  items-center
  h-6
  px-2.5
  rounded-full
  bg-fill-2
`;

const PillText = tiwi.text`
  text-xs
  text-primary
`;

const Card = tiwi(Column)`
  justify-center
  w-[200px]
  h-16
  px-3
  gap-0.5
  rounded-lg
  corner-continuous
  bg-fill-2
`;

const CardTitle = tiwi.text`
  text-sm
  font-semibold
  text-primary
`;

const CardText = tiwi.text`
  text-xs
  text-secondary
`;

const Counter = tiwi(Row)`
  items-center
  gap-3
  h-6
  text-lg
  text-primary
`;

const Latest = tiwi.text`
  text-xs
  text-tertiary
`;

const Boxes = tiwi(Column)`
  gap-2
`;

const Box = tiwi(Row)`
  items-center
  gap-3
`;

const BoxName = tiwi.text`
  text-xs
  text-tertiary
  w-12
`;

const BoxFrame = tiwi(Row)`
  items-center
  w-[240px]
  h-7
  px-2
  rounded-md
  corner-continuous
  bg-fill-1
  text-sm
  text-primary
`;

const Centered = tiwi(Column)`
  items-center
  gap-2
  w-[280px]
  py-3
  rounded-lg
  corner-continuous
  bg-fill-1
`;

const Group = tiwi(Column)`
  items-center
  gap-2
`;

const Avatar = tiwi(Row)`
  items-center
  justify-center
  size-12
  rounded-full
  bg-fill-2
`;

const Name = tiwi.text`
  text-base
  font-semibold
  text-primary
`;

const Field = tiwi(Row)`
  items-center
  w-[180px]
  h-7
  px-2
  rounded-md
  corner-continuous
  bg-fill-2
`;

const FieldText = tiwi.text`
  text-sm
  text-tertiary
`;

const SignedIn = tiwi.text`
  text-sm
  text-secondary
`;

const Controls = tiwi(Row)`
  gap-2
`;

const Held = tiwi.view`
  relative
  h-6
  text-lg
  font-semibold
  text-primary
`;

const HeldText = tiwi.text`
  text-lg
  font-semibold
  text-primary
`;

//
// Component.
//

// Steps through a list on a button and, when timed, every `ms`.
const useCycle = (count: number, ms: number, isTimed: boolean) => {
  const [index, setIndex] = useState(0);

  useEffect(() => {
    if (!isTimed || isSnapshot()) {
      return undefined;
    }
    const timer = setInterval(() => setIndex((i) => (i + 1) % count), ms);
    return () => clearInterval(timer);
  }, [count, ms, isTimed]);

  return [index, () => setIndex((i) => (i + 1) % count)] as const;
};

const TitleDemo: FC<DemoProps> = props => {
  const { settings, isTimed } = props;
  const [index, next] = useCycle(TITLES.length, 2000, isTimed);

  return (
    <Demo>
      <DemoCaption>A title (a new one every 2 s with the timer on)</DemoCaption>
      <Title>
        <CrossFade duration={settings.duration} blurFade={settings.blurFade} resize={settings.resize} whileChanging={settings.whileChanging} youngMs={settings.youngMs} testID="cf-title">{TITLES[index]}</CrossFade>
      </Title>
      <Controls>
        <Button testID="cf-title-next" onPress={next}>Next Title</Button>
      </Controls>
    </Demo>
  );
};

const StatusDemo: FC<DemoProps> = props => {
  const { settings, isTimed } = props;
  const [index, next] = useCycle(STATUSES.length, 2600, isTimed);

  return (
    <Demo>
      <DemoCaption>A status line of changing length, with a link after it</DemoCaption>
      <StatusLine>
        <StatusLabel>Status:</StatusLabel>
        <CrossFade duration={settings.duration} blurFade={settings.blurFade} resize={settings.resize} whileChanging={settings.whileChanging} youngMs={settings.youngMs} testID="cf-status">{STATUSES[index]}</CrossFade>
        <StatusMore>Details</StatusMore>
      </StatusLine>
      <Controls>
        <Button testID="cf-status-next" onPress={next}>Next Status</Button>
      </Controls>
    </Demo>
  );
};

const IconDemo: FC<DemoProps> = props => {
  const { settings, isTimed } = props;
  const [index, next] = useCycle(ICONS.length, 1500, isTimed);
  const shown = ICONS[index] ?? ICONS[0];

  return (
    <Demo>
      <DemoCaption>An icon (the element form, keyed by the icon's name)</DemoCaption>
      <IconLine>
        <CrossFade contentKey={shown.name} duration={settings.duration} blurFade={settings.blurFade} resize={settings.resize} whileChanging={settings.whileChanging} youngMs={settings.youngMs} label={shown.name} testID="cf-icon">
          <Icon icon={shown.icon} size={20} />
        </CrossFade>
        <Neighbor>{shown.name}</Neighbor>
      </IconLine>
      <Controls>
        <Button testID="cf-icon-next" onPress={next}>Next Icon</Button>
      </Controls>
    </Demo>
  );
};

const SizeDemo: FC<DemoProps> = props => {
  const { settings, isTimed } = props;
  const [index, next] = useCycle(2, 2400, isTimed);
  const isLarge = index === 1;

  return (
    <Demo>
      <DemoCaption>An element of another size: a pill and a card, with neighbors beside and below</DemoCaption>
      <Stack>
        <Beside>
          <CrossFade contentKey={isLarge ? "card" : "pill"} duration={settings.duration} blurFade={settings.blurFade} resize={settings.resize} whileChanging={settings.whileChanging} youngMs={settings.youngMs} label={isLarge ? "Card" : "Pill"} testID="cf-size">
            {isLarge ? (
              <Card>
                <CardTitle>Downloading update</CardTitle>
                <CardText>38 of 120 MB</CardText>
              </Card>
            ) : (
              <Pill>
                <PillText>Update ready</PillText>
              </Pill>
            )}
          </CrossFade>
          <Neighbor>beside</Neighbor>
        </Beside>
        <Neighbor>below</Neighbor>
      </Stack>
      <Controls>
        <Button testID="cf-size-next" onPress={next}>Swap</Button>
      </Controls>
    </Demo>
  );
};

// A centered group that changes size, as the lock screen's (T310): a person, a name and a field,
// then the same person signed in, with a line under the group.
const CenteredDemo: FC<DemoProps> = props => {
  const { settings, isTimed } = props;
  const [index, next] = useCycle(2, 2400, isTimed);
  const isSignedIn = index === 1;

  return (
    <Demo>
      <DemoCaption>A centered group of changing size, with a line under it</DemoCaption>
      <Centered>
        <CrossFade contentKey={isSignedIn ? "signed-in" : "password"} align="center" duration={settings.duration} blurFade={settings.blurFade} resize={settings.resize} whileChanging={settings.whileChanging} youngMs={settings.youngMs} label={isSignedIn ? "Signed in" : "Password"} className="self-stretch" testID="cf-centered">
          {isSignedIn ? (
            <Group>
              <Avatar>
                <Icon icon={sun} size={20} />
              </Avatar>
              <SignedIn>Signed in</SignedIn>
            </Group>
          ) : (
            <Group>
              <Avatar>
                <Icon icon={moon} size={20} />
              </Avatar>
              <Name>Account Holder</Name>
              <Field>
                <FieldText>Password</FieldText>
              </Field>
            </Group>
          )}
        </CrossFade>
        <Neighbor>below the group</Neighbor>
      </Centered>
      <Controls>
        <Button testID="cf-centered-next" onPress={next}>Swap</Button>
      </Controls>
    </Demo>
  );
};

const FastDemo: FC<DemoProps> = props => {
  const { settings } = props;
  const [count, setCount] = useState(1);
  const flood = useRef<{ timer: ReturnType<typeof setInterval>; until: number } | undefined>(undefined);

  useEffect(() => () => clearInterval(flood.current?.timer), []);

  const three = () => {
    clearInterval(flood.current?.timer);
    [0, 60, 120].forEach((at) => setTimeout(() => setCount((c) => c + 1), at));
  };

  const start = (ms: number) => {
    clearInterval(flood.current?.timer);
    const until = performance.now() + FLOOD_MS;
    const timer = setInterval(() => {
      setCount((c) => c + 1);
      if (performance.now() > until) {
        clearInterval(timer);
      }
    }, ms);
    flood.current = { timer, until };
  };

  return (
    <Demo>
      <DemoCaption>Fast changes: three in 120 ms, as quick presses make; or a stream for 2 s. It ends on the latest</DemoCaption>
      <Counter>
        <CrossFade duration={settings.duration} blurFade={settings.blurFade} resize={settings.resize} whileChanging={settings.whileChanging} youngMs={settings.youngMs} testID="cf-fast">{`Item ${count}`}</CrossFade>
        <Latest>{`latest: ${count}`}</Latest>
      </Counter>
      <Controls>
        <Button testID="cf-fast-three" onPress={three}>Three Quick</Button>
      </Controls>
      <Controls>
        <Button testID="cf-fast-5" onPress={() => start(5)}>Every 5 ms</Button>
        <Button testID="cf-fast-frame" onPress={() => start(16)}>Every Frame</Button>
        <Button testID="cf-fast-100" onPress={() => start(100)}>Every 100 ms</Button>
      </Controls>
    </Demo>
  );
};

const AlignDemo: FC<DemoProps> = props => {
  const { settings, isTimed } = props;
  const [index, next] = useCycle(TITLES.length, 2000, isTimed);
  const aligns = ["start", "center", "end"] as const;

  return (
    <Demo>
      <DemoCaption>In a box wider than the text: start, center, end</DemoCaption>
      <Boxes>
        {aligns.map((align) => (
          <Box key={align}>
            <BoxName>{align}</BoxName>
            <BoxFrame>
              <CrossFade align={align} duration={settings.duration} blurFade={settings.blurFade} resize={settings.resize} whileChanging={settings.whileChanging} youngMs={settings.youngMs} className="grow" testID={`cf-align-${align}`}>{TITLES[index]}</CrossFade>
            </BoxFrame>
          </Box>
        ))}
      </Boxes>
      <Controls>
        <Button testID="cf-align-next" onPress={next}>Next Title</Button>
      </Controls>
    </Demo>
  );
};

const ReducedDemo: FC<DemoProps> = props => {
  const { settings, isTimed } = props;
  const [index, next] = useCycle(TITLES.length, 2000, isTimed);

  return (
    <Demo>
      <DemoCaption>Reduced motion, a stand-in: no blur, a 0.2 s fade (the system's setting does this to every cross-fade)</DemoCaption>
      <Title>
        <CrossFade duration={200} blurFade="none" resize={settings.resize} whileChanging={settings.whileChanging} youngMs={settings.youngMs} testID="cf-reduced">{TITLES[index]}</CrossFade>
      </Title>
      <Controls>
        <Button testID="cf-reduced-next" onPress={next}>Next Title</Button>
      </Controls>
    </Demo>
  );
};

// The middle of a change, held still: both texts at half opacity, each blurred by half the radius,
// drawn by hand so that a still picture shows it.
const HalfWay: FC<HalfWayProps> = props => {
  const { blur, from, to } = props;

  return (
    <Demo>
      <DemoCaption>{`Half way, held still (blur ${blur} pt on each)`}</DemoCaption>
      <Held role="none">
        <HeldText role="none" style={{ opacity: 0.5, blur }}>{to}</HeldText>
        <HeldText role="none" style={{ abs: [0, 0], opacity: 0.5, blur }}>{from}</HeldText>
      </Held>
    </Demo>
  );
};

// The page, with its knobs.
const CrossFadePage: FC = () => {
  const k = useKnobs({
    fade: knob<"blur" | "plain">("blur", ["blur", "plain"]),
    radius: knob<number>(0),
    duration: knob<"200" | "250" | "300">("250", ["200", "250", "300"]),
    resize: knob<"animated" | "instant">("animated", ["animated", "instant"]),
    whileChanging: knob<"wait" | "interrupt" | "replace">("wait", ["wait", "interrupt", "replace"]),
    young: knob<number>(0.5),
    timer: knob<"on" | "off">("on", ["on", "off"]),
  });
  const radius = RADII[Math.round(k.radius)] ?? "bySize";
  const settings: Settings = {
    duration: Number(k.duration) as Settings["duration"],
    blurFade: k.fade === "plain" ? "none" : radius,
    resize: k.resize,
    whileChanging: k.whileChanging,
    youngMs: Math.round(Number(k.duration) * k.young),
  };
  const isTimed = k.timer === "on";
  // By size, a line of 18-point text (24 points high) blurs by 3 points (an eighth of 24).
  const fullBlur = settings.blurFade === "none" ? 0 : settings.blurFade === "bySize" ? 3 : settings.blurFade;

  return (
    <Page>
      <Notes>
        <Note>What to look at: when the content changes, the old leaves where it stood, blurring as it fades out, while the new one sharpens as it fades in, in the same place. Nothing moves when the page first appears. The status line's box takes the new length on a spring, so the link after it slides; with Instant it jumps and the old text fades over it. A change that comes during a cross-fade (try the fast changes, or press Next Title quickly), by the While changing switch: Held waits for the fade to end, then goes straight to the latest; At once starts every change at once, what was arriving leaving from where it is; At once, replacing a young arrival puts the latest content in place of what is arriving while it is young (Young), and starts at once after.</Note>
        <Note>Proposals to judge: the default duration, 0.25 s, ease-out; the blur by size (a line of text blurs by 2 to 3 points: the animated number's round, T283, is raising that for text, and making the blur trail the fade, which this control takes when it lands); the box's size on a spring; and which of the three While changing settings is the one behaviour (T342).</Note>
      </Notes>
      <Knobs>
        <Knob>
          <Caption>Fade</Caption>
          <SegmentedControl label="Fade" options={[...FADES]} value={k.fade} size="small" testID="cf-k-fade" onChange={(v) => setKnobs({ fade: v })} />
        </Knob>
        <RadiusKnob>
          <Caption>{`Blur radius: ${radius === "bySize" ? "by size" : `${radius} pt`}`}</Caption>
          <Slider label="Blur radius" value={k.radius} min={0} max={RADII.length - 1} step={1} size="small" isDisabled={k.fade === "plain"} testID="cf-k-radius" onChange={(v) => setKnobs({ radius: v })} />
        </RadiusKnob>
        <Knob>
          <Caption>Duration</Caption>
          <SegmentedControl label="Duration" options={[...DURATIONS]} value={k.duration} size="small" testID="cf-k-duration" onChange={(v) => setKnobs({ duration: v })} />
        </Knob>
        <Knob>
          <Caption>Box size</Caption>
          <SegmentedControl label="Box size" options={[...RESIZES]} value={k.resize} size="small" testID="cf-k-resize" onChange={(v) => setKnobs({ resize: v })} />
        </Knob>
        <Knob>
          <Caption>While changing</Caption>
          <SegmentedControl label="While changing" options={[...WHILE_CHANGING]} value={k.whileChanging} size="small" testID="cf-k-while" onChange={(v) => setKnobs({ whileChanging: v })} />
        </Knob>
        <RadiusKnob>
          <Caption>{`Young: ${Math.round(k.young * 100)}% of the fade (${settings.youngMs} ms)`}</Caption>
          <Slider label="Young" value={k.young} min={0.1} max={1} step={0.1} size="small" isDisabled={k.whileChanging !== "replace"} testID="cf-k-young" onChange={(v) => setKnobs({ young: v })} />
        </RadiusKnob>
        <Knob>
          <Caption>Timer</Caption>
          <SegmentedControl label="Timer" options={[...TIMERS]} value={k.timer} size="small" testID="cf-k-timer" onChange={(v) => setKnobs({ timer: v })} />
        </Knob>
      </Knobs>
      <Demos>
        <DemoRow>
          <TitleDemo settings={settings} isTimed={isTimed} />
          <StatusDemo settings={settings} isTimed={isTimed} />
          <IconDemo settings={settings} isTimed={isTimed} />
        </DemoRow>
        <DemoRow>
          <SizeDemo settings={settings} isTimed={isTimed} />
          <CenteredDemo settings={settings} isTimed={isTimed} />
          <AlignDemo settings={settings} isTimed={isTimed} />
        </DemoRow>
        <DemoRow>
          <FastDemo settings={settings} isTimed={isTimed} />
          <ReducedDemo settings={settings} isTimed={isTimed} />
          <HalfWay blur={fullBlur / 2} from={TITLES[0]} to={TITLES[1]} />
        </DemoRow>
      </Demos>
    </Page>
  );
};

//
// Entries.
//

export const CrossFades = entry("Blur cross-fade", () => <CrossFadePage />, { group: "Components/Cross-fade", size: "content", moving: true });
