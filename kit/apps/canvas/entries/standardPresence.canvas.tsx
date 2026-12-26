// The standard entrance and exit (D229, T1596; docs/motion.md), by the names an app takes them by:
// `enter-standard` and `exit-standard`, and each with `-blur`. A small, a middle and a large panel
// appear and leave, without the blur and with it beside each other, on plain ground and in the
// material over a picture, every two seconds or by the button. The two move alike; the blur goes by
// each panel's size.
import { useEffect, type FC } from "react";
import { entry, isSnapshot, knob, setKnobs, useKnobs } from "@rouge-kit/canvas";
import { tiwi } from "@rouge-kit/style";
import { Button, Checkbox, Column, Icon, Row } from "@rouge-kit/components";
import { bellCheck } from "@rouge-kit/icons";

//
// Types.
//

type Ground = (typeof GROUNDS)[number]["id"];

type Size = (typeof SIZES)[number];

type Presence = (typeof PRESENCES)[number]["id"];

//
// Constants.
//

const CYCLE_MS = 2000;

const GROUNDS = [
  { id: "plain", label: "On plain ground" },
  { id: "material", label: "On the blurred material" },
] as const;

const SIZES = ["small", "middle", "large"] as const;

const PRESENCES = [
  { id: "plain", label: "Without a blur" },
  { id: "blur", label: "With a blur" },
] as const;

const LINES = ["Rename", "Duplicate", "Move to…", "Share", "Delete"] as const;

//
// Props.
//

interface SpecimenProps {
  readonly ground: Ground;
  readonly size: Size;
  readonly presence: Presence;
}

interface AllGroundsProps {
  readonly isShown: boolean;
}

//
// Style.
//

const Page = tiwi(Column)`
  gap-5
  w-[1180px]
`;

const Note = tiwi.text`
  text-sm
  text-secondary
  whitespace-normal
  w-[760px]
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
  w-[580px]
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
        left-[90px]
        top-[40px]
        size-[190px]
        bg-amber-400
      `,
      middle: `
        left-[250px]
        top-[190px]
        size-[150px]
        bg-sky-400
      `,
      bottom: `
        left-[390px]
        top-[250px]
        size-[170px]
        bg-rose-400
      `,
    },
  }}
`;

const Pair = tiwi(Row)`
  gap-5
`;

const PresenceName = tiwi.text`
  w-[260px]
  text-xs

  ${{
    ground: {
      plain: `text-secondary`,
      material: `text-white/80`,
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
      {size === "large" && (
        <>
          <Title>Options</Title>
          {LINES.map((line) => <Item key={line}><Line>{line}</Line></Item>)}
        </>
      )}
    </Panel>
  );
};

const AllGrounds: FC<AllGroundsProps> = props => {
  const { isShown } = props;
  return (
    <Grounds>
      {GROUNDS.map(({ id: ground, label }) => (
        <GroundColumn key={ground}>
          <GroundName>{label}</GroundName>
          <GroundBox $ground={ground}>
            {ground === "material" && (["top", "middle", "bottom"] as const).map((at) => <Shape key={at} $at={at} />)}
            <Pair>
              {PRESENCES.map((p) => <PresenceName key={p.id} $ground={ground}>{p.label}</PresenceName>)}
            </Pair>
            {SIZES.map((size) => (
              <Pair key={size}>
                {PRESENCES.map(({ id: presence }) => (
                  <Place key={presence} $size={size}>
                    {isShown && <Specimen ground={ground} size={size} presence={presence} />}
                  </Place>
                ))}
              </Pair>
            ))}
          </GroundBox>
        </GroundColumn>
      ))}
    </Grounds>
  );
};

const StandardPresencePage: FC = () => {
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
      <Note>Whatever appears or leaves takes one of these two. Both move alike: in over 0.25 seconds from 96% of their size, out over 0.2 seconds. With a blur, a panel also blurs as it fades, by its size: 3.5 points for the small one, 8 for the middle one and 12, the most, for the large one. Under reduced motion both only fade.</Note>
      <Controls>
        <Button testID="sp-toggle" onPress={() => setKnobs({ cycle: false, shown: !k.shown })}>{k.shown ? "Hide" : "Show"}</Button>
        <Checkbox isChecked={k.cycle} testID="sp-cycle" onChange={(isOn) => setKnobs({ cycle: isOn })}>Every two seconds</Checkbox>
      </Controls>
      <AllGrounds isShown={k.shown} />
    </Page>
  );
};

//
// Entries.
//

export const StandardPresence = entry("The standard entrance and exit", () => <StandardPresencePage />, { group: "Foundations/Motion", size: "content", moving: true, keywords: ["appear", "leave", "blur"] });
