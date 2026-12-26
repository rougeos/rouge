// The standard entrance and exit (D229, T1596; docs/motion.md), by the names an app takes them by:
// `enter-standard` and `exit-standard`, and each with `-blur`. A small, a middle and a large panel
// appear and leave, on plain ground and in the material over a picture, every two seconds or by the
// button. The two move alike; the blur goes by each panel's size.
//
// Three entries, not one page: every panel enters as its page opens, and with all twelve on one the
// first picture took the software painter 120 ms. A panel at rest costs nothing for its names.
import { useEffect, type FC } from "react";
import { entry, isSnapshot, knob, setKnobs, useKnobs } from "@rouge-kit/canvas";
import { tiwi } from "@rouge-kit/style";
import { Button, Checkbox, Column, Icon, Row } from "@rouge-kit/components";
import { bellCheck } from "@rouge-kit/icons";

//
// Types.
//

type Ground = typeof PLAIN | typeof MATERIAL;

type Size = "small" | "middle" | "large" | "lesser";

type Presence = "plain" | "blur";

//
// Constants.
//

const CYCLE_MS = 2000;

const PLAIN = { id: "plain", label: "On plain ground" } as const;

const MATERIAL = { id: "material", label: "On the blurred material" } as const;

const SIZES: readonly Size[] = ["small", "middle", "large"];

// On the material with a blur the large panel is a lesser one, with the same 12 points of blur: the
// two together cost the software painter the most.
const LESSER_SIZES: readonly Size[] = ["small", "middle", "lesser"];

const LINES = ["Rename", "Duplicate", "Move to…", "Share", "Delete"] as const;

const MOTION_NOTE = "In over 0.25 seconds from 96% of its size, out over 0.2 seconds. Under reduced motion it only fades.";

const BLUR_NOTE = "It moves as the one without a blur does, and also blurs as it fades, by its size: 3.5 points for the small panel, 8 for the middle one and 12, the most, for the large one. Under reduced motion it only fades.";

const OPTIONS = { group: "Foundations/Motion", size: "content", moving: true, keywords: ["appear", "leave", "blur"] } as const;

//
// Props.
//

interface SpecimenProps {
  readonly ground: Ground["id"];
  readonly size: Size;
  readonly presence: Presence;
}

interface StandardPresencePageProps {
  readonly note: string;
  readonly grounds: readonly Ground[];
  readonly sizes: readonly Size[];
  readonly presence: Presence;
}

//
// Style.
//

const Page = tiwi(Column)`
  gap-5
  w-[620px]
`;

const Note = tiwi.text`
  text-sm
  text-secondary
  whitespace-normal
  w-[620px]
`;

const Controls = tiwi(Row)`
  items-center
  gap-4
`;

const Grounds = tiwi(Row)`
  items-start
  gap-5
`;

const GroundColumn = tiwi(Column)`
  gap-2
`;

const GroundName = tiwi.text`
  text-sm
  font-semibold
  text-primary
`;

const GroundBox = tiwi(Column)`
  relative
  overflow-hidden
  gap-4
  w-[300px]
  p-5
  rounded-xl
  corner-continuous

  ${{
    ground: {
      plain: `
        bg-fill-1
      `,
      material: `
        bg-linear-to-br
        from-[#3d4a5c]
        via-[#5b4a6b]
        to-[#8a6a52]
      `,
    },
  }}
`;

// The picture under the material: shapes with an edge, so that the material's own blur is seen.
const Shape = tiwi.view`
  absolute
  rounded-full

  ${{
    at: {
      top: `
        left-[70px]
        top-[-30px]
        size-[150px]
        bg-amber-400
      `,
      middle: `
        left-[180px]
        top-[90px]
        size-[150px]
        bg-sky-400
      `,
      bottom: `
        left-[-40px]
        top-[190px]
        size-[170px]
        bg-rose-400
      `,
    },
  }}
`;

// A panel's place, kept while the panel is gone.
const Place = tiwi(Row)`
  w-[260px]

  ${{
    size: {
      small: `h-[28px]`,
      middle: `h-[64px]`,
      large: `h-[240px]`,
      lesser: `h-[140px]`,
    },
  }}
`;

// What appears and leaves. The blur by its size: an eighth of its smaller side, 12 at most.
const Panel = tiwi(Column)`
  border-hairline
  border-line-1
  corner-continuous
  shadow-menu

  ${{
    ground: {
      plain: `
        bg-surface-1
        dark:bg-surface-2
      `,
      material: `
        bg-material
        backdrop-material
      `,
    },
    size: {
      small: `
        items-center
        justify-center
        w-[96px]
        h-[28px]
        px-3
        rounded-lg
      `,
      middle: `
        justify-center
        w-[260px]
        h-[64px]
        px-3
        rounded-xl
      `,
      large: `
        gap-1
        w-[260px]
        h-[240px]
        p-4
        rounded-2xl
      `,
      lesser: `
        gap-1
        w-[200px]
        h-[140px]
        p-4
        rounded-2xl
      `,
    },
    presence: {
      plain: `
        enter-standard
        exit-standard
      `,
      blur: `
        enter-standard-blur
        exit-standard-blur
      `,
    },
  }}
`;

const Notice = tiwi(Row)`
  items-center
  gap-3
`;

const Title = tiwi.text`
  text-sm
  font-semibold
  text-primary
`;

const Line = tiwi.text`
  text-sm
  text-secondary
`;

const Item = tiwi(Row)`
  items-center
  h-8
`;

//
// Component.
//

const Specimen: FC<SpecimenProps> = props => {
  const { ground, size, presence } = props;
  return (
    <Panel $ground={ground} $size={size} $presence={presence} testID={`sp-${ground}-${size}-${presence}`}>
      {size === "small" && <Line>Copied</Line>}
      {size === "middle" && (
        <Notice>
          <Icon icon={bellCheck} size={24} label="Reminder" />
          <Column>
            <Title>Reminder</Title>
            <Line>Call the workshop at four</Line>
          </Column>
        </Notice>
      )}
      {(size === "large" || size === "lesser") && (
        <>
          <Title>Options</Title>
          {LINES.slice(0, size === "large" ? 5 : 2).map((line) => <Item key={line}><Line>{line}</Line></Item>)}
        </>
      )}
    </Panel>
  );
};

const StandardPresencePage: FC<StandardPresencePageProps> = props => {
  const { note, grounds, sizes, presence } = props;
  const k = useKnobs({
    shown: knob<boolean>(true, [true, false]),
    cycle: knob<boolean>(true, [true, false]),
  });

  useEffect(() => {
    if (!k.cycle || isSnapshot()) {
      return undefined;
    }
    const timer = setTimeout(() => setKnobs({ shown: !k.shown }), CYCLE_MS);
    return () => clearTimeout(timer);
  }, [k.cycle, k.shown]);

  return (
    <Page>
      <Note>{note}</Note>
      <Controls>
        <Button testID="sp-toggle" onPress={() => setKnobs({ cycle: false, shown: !k.shown })}>{k.shown ? "Hide" : "Show"}</Button>
        <Checkbox isChecked={k.cycle} testID="sp-cycle" onChange={(isOn) => setKnobs({ cycle: isOn })}>Every two seconds</Checkbox>
      </Controls>
      <Grounds>
        {grounds.map(({ id: ground, label }) => (
          <GroundColumn key={ground}>
            <GroundName>{label}</GroundName>
            <GroundBox $ground={ground}>
              {ground === "material" && (["top", "middle", "bottom"] as const).map((at) => <Shape key={at} $at={at} />)}
              {sizes.map((size) => (
                <Place key={size} $size={size}>
                  {k.shown && <Specimen ground={ground} size={size} presence={presence} />}
                </Place>
              ))}
            </GroundBox>
          </GroundColumn>
        ))}
      </Grounds>
    </Page>
  );
};

//
// Entries.
//

export const StandardPresence = entry(
  "The standard entrance and exit",
  () => <StandardPresencePage note={MOTION_NOTE} grounds={[PLAIN, MATERIAL]} sizes={SIZES} presence="plain" />,
  OPTIONS,
);

export const StandardPresenceBlur = entry(
  "The standard entrance and exit, with a blur",
  () => <StandardPresencePage note={BLUR_NOTE} grounds={[PLAIN]} sizes={SIZES} presence="blur" />,
  OPTIONS,
);

export const StandardPresenceBlurMaterial = entry(
  "The standard entrance and exit, with a blur on the material",
  () => <StandardPresencePage note={BLUR_NOTE} grounds={[MATERIAL]} sizes={LESSER_SIZES} presence="blur" />,
  OPTIONS,
);
