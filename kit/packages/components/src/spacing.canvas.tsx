// Which space goes where, drawn (T454; kit/docs/spacing.md has the whole table and the rules). Each
// example is drawn with the class it names, so a value changed in the theme is seen here.
import type { FC, ReactNode } from "react";
import { entry } from "@rouge-kit/canvas";
import { t, type Text as Words } from "@rouge-kit/intl";
import { tiwi } from "@rouge-kit/style";
import { Row } from "./row.tsx";
import { Column } from "./column.tsx";
import { Text } from "./text.tsx";

//
// Props.
//

interface RecipeProps {
  readonly place: Words;
  readonly points: string;
  readonly write: string;
  readonly children: ReactNode;
}

//
// Style.
//

const Page = tiwi(Column)`
  gap-fields
`;

const Line = tiwi(Row)`
  items-center
  gap-fields
`;

const Place = tiwi.view`
  w-[220px]
  shrink-0
`;

const Points = tiwi.view`
  w-8
  shrink-0
`;

const Write = tiwi.view`
  w-[176px]
  shrink-0
`;

const Ground = tiwi.view`
  flex
  bg-fill-1
  rounded-md
  corner-continuous
`;

const Block = tiwi.view`
  w-8
  h-4
  bg-accent
`;

const Icon = tiwi(Ground)`
  flex-row
  gap-icon
`;

const Related = tiwi(Ground)`
  flex-row
  gap-related
`;

const Controls = tiwi(Ground)`
  flex-row
  gap-controls
`;

const Fields = tiwi(Ground)`
  flex-col
  gap-fields
`;

const Section = tiwi(Ground)`
  flex-col
  gap-section
`;

const Bar = tiwi(Ground)`
  p-controls
`;

const Panel = tiwi(Ground)`
  p-panel
`;

const Dialog = tiwi(Ground)`
  p-dialog
`;

const Sheet = tiwi(Ground)`
  p-page
`;

const Inset = tiwi(Ground)`
  flex-col
  w-20
`;

const Selection = tiwi.view`
  flex
  mx-row-inset
  px-row
  bg-fill-3
  rounded-md
  corner-continuous
`;

//
// Component.
//

const Recipe: FC<RecipeProps> = props => {
  const { place, points, write, children } = props;
  return (
    <Line>
      <Place><Text>{place}</Text></Place>
      <Points><Text>{points}</Text></Points>
      <Write><Text $tone="secondary">{write}</Text></Write>
      {children}
    </Line>
  );
};

export const Recipes = entry("Spacing: the recipes", () => (
  <Page>
    <Recipe place={t`An icon to its label`} points="6" write="gap-icon"><Icon><Block /><Block /></Icon></Recipe>
    <Recipe place={t`Controls that belong together`} points="4" write="gap-related"><Related><Block /><Block /></Related></Recipe>
    <Recipe place={t`Controls side by side`} points="8" write="gap-controls"><Controls><Block /><Block /></Controls></Recipe>
    <Recipe place={t`Fields, and the parts of a panel`} points="12" write="gap-fields"><Fields><Block /><Block /></Fields></Recipe>
    <Recipe place={t`Groups on a page`} points="24" write="gap-section"><Section><Block /><Block /></Section></Recipe>
    <Recipe place={t`A bar of controls`} points="8" write="p-controls gap-controls"><Bar><Block /></Bar></Recipe>
    <Recipe place={t`A panel or a card`} points="12" write="p-panel"><Panel><Block /></Panel></Recipe>
    <Recipe place={t`A dialog`} points="20" write="p-dialog"><Dialog><Block /></Dialog></Recipe>
    <Recipe place={t`A page`} points="20" write="p-page"><Sheet><Block /></Sheet></Recipe>
    <Recipe place={t`A row: outside its selection, inside it`} points="10, 6" write="mx-row-inset px-row"><Inset><Selection><Block /></Selection></Inset></Recipe>
  </Page>
), { group: "Foundations/Spacing", size: [640, 560] });
