// The accents as text (T862): each accent the Settings prototype offers (T372, accentChooser.tsx)
// as an action's label on the window's content, as it is and in the shade proposed for text. The
// shades are the accent mixed in Oklab with black in light, or with white in dark, by the smallest
// step that reaches 4.5 to 1 on a grouped panel in light and on a card in dark; an accent that
// reaches it already is left alone.
import type { FC } from "react";
import { tiwi } from "@rouge-kit/style";
import { Tr, t } from "@rouge-kit/intl";
import { Column, Row } from "@rouge-kit/components";

//
// Constants.
//

const ACCENTS = [
  { key: "yellow", name: t`Yellow`, today: t`1.9 light, 7.0 dark`, proposed: t`4.9 light, 7.0 dark` },
  { key: "orange", name: t`Orange`, today: t`2.8 light, 7.3 dark`, proposed: t`4.8 light, 7.3 dark` },
  { key: "red", name: t`Red`, today: t`3.9 light, 5.2 dark`, proposed: t`4.9 light, 5.2 dark` },
  { key: "pink", name: t`Pink`, today: t`3.8 light, 5.3 dark`, proposed: t`4.9 light, 5.3 dark` },
  { key: "violet", name: t`Violet`, today: t`5.2 light, 4.0 dark`, proposed: t`5.2 light, 5.0 dark` },
  { key: "blue", name: t`Blue`, today: t`3.3 light, 6.3 dark`, proposed: t`4.8 light, 6.3 dark` },
  { key: "teal", name: t`Teal`, today: t`3.1 light, 6.7 dark`, proposed: t`4.8 light, 6.7 dark` },
  { key: "green", name: t`Green`, today: t`3.2 light, 6.5 dark`, proposed: t`4.8 light, 6.5 dark` },
  { key: "graphite", name: t`Graphite`, today: t`3.3 light, 6.2 dark`, proposed: t`4.9 light, 6.2 dark` },
] as const;

//
// Style.
//

const Card = tiwi(Column)`
  w-[620px]
  px-4
  py-2
  rounded-xl
  corner-continuous
  bg-window-content
  border
  border-line-0
`;

const Line = tiwi(Row)`
  items-center
  h-9
`;

const Name = tiwi.text`
  w-[100px]
  text-xs
  text-primary
`;

const Head = tiwi.text`
  w-[240px]
  text-xs
  font-semibold
  text-primary
`;

const Sample = tiwi(Row)`
  items-center
  gap-3
  w-[240px]
`;

const Action = tiwi.text`
  w-[56px]
  text-sm
  font-medium

  ${{
    today: {
      yellow: "text-accent",
      orange: "text-[#f97316]",
      red: "text-[#e5484d]",
      pink: "text-[#e93d82]",
      violet: "text-[#8e4ec6]",
      blue: "text-[#0090ff]",
      teal: "text-[#12a594]",
      green: "text-[#30a46c]",
      graphite: "text-[#8b8d98]",
    },
    proposed: {
      yellow: `
        text-[#926a00]
        dark:text-accent
      `,
      orange: `
        text-[#b9540d]
        dark:text-[#f97316]
      `,
      red: `
        text-[#ca3e43]
        dark:text-[#e5484d]
      `,
      pink: `
        text-[#cb3470]
        dark:text-[#e93d82]
      `,
      violet: `
        text-[#8e4ec6]
        dark:text-[#9b65ce]
      `,
      blue: `
        text-[#0073ce]
        dark:text-[#0090ff]
      `,
      teal: `
        text-[#0b8072]
        dark:text-[#12a594]
      `,
      green: `
        text-[#248154]
        dark:text-[#30a46c]
      `,
      graphite: `
        text-[#6f7079]
        dark:text-[#8b8d98]
      `,
    },
  }}
`;

const Ratio = tiwi.text`
  text-xs
  text-secondary
`;

//
// Component.
//

export const FaintAccents: FC = () => (
  <Card>
    <Line>
      <Name />
      <Head><Tr>The accent itself</Tr></Head>
      <Head><Tr>Its shade for text</Tr></Head>
    </Line>
    {ACCENTS.map(accent => (
      <Line key={accent.key}>
        <Name>{accent.name}</Name>
        <Sample><Action $today={accent.key}><Tr>See All</Tr></Action><Ratio>{accent.today}</Ratio></Sample>
        <Sample><Action $proposed={accent.key}><Tr>See All</Tr></Action><Ratio>{accent.proposed}</Ratio></Sample>
      </Line>
    ))}
  </Card>
);
