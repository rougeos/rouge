// The toolbar of T1604's window: the library's, with the buttons for a window's material and a title
// whose second line has the second gray proposed in T862.
import type { FC } from "react";
import { tiwi } from "@rouge-kit/style";
import { Tr, t, type Text } from "@rouge-kit/intl";
import { Column, Icon, Row, Toolbar, ToolbarSpace } from "@rouge-kit/components";
import { chevronLeft, chevronRight, search } from "@rouge-kit/icons";

//
// Props.
//

interface RoundToolbarProps {
  readonly title: Text;
  readonly subtitle: Text;
}

//
// Style.
//

const Buttons = tiwi(Row)`
  shrink-0
  rounded-lg
  corner-continuous
  bg-material-control
  shadow-material-control
`;

const Button = tiwi(Row)`
  items-center
  justify-center
  size-7
  text-primary
  inactive:text-secondary
  dark:inactive:text-white/68

  ${{
    disabled: "opacity-40",
  }}
`;

const Joint = tiwi.view`
  w-px
  h-4
  self-center
  bg-line-1
`;

const Titles = tiwi(Column)`
  justify-center
  min-w-0
  shrink
`;

const Title = tiwi.text`
  text-xs
  font-semibold
  text-primary
  inactive:text-secondary
  dark:inactive:text-white/68
  truncate
`;

const Subtitle = tiwi.text`
  text-[11px]
  leading-[14px]
  text-secondary
  dark:text-white/68
  truncate
`;

// The text starts past the field's 1 pt border too, which this copy does not draw.
const Field = tiwi(Row)`
  items-center
  gap-[7px]
  w-[150px]
  h-7
  px-2.5
  rounded-lg
  corner-continuous
  bg-fill-2
  text-secondary
  dark:text-white/68
  shrink
`;

const Placeholder = tiwi.text`
  text-sm
`;

//
// Component.
//

export const RoundToolbar: FC<RoundToolbarProps> = props => {
  const { title, subtitle } = props;

  return (
    <Toolbar label={title}>
      <Buttons role="group" aria-label={t`Navigation`}>
        <Button><Icon icon={chevronLeft} size={16} /></Button>
        <Joint role="none" />
        <Button $disabled><Icon icon={chevronRight} size={16} /></Button>
      </Buttons>
      <Titles role="group">
        <Title>{title}</Title>
        <Subtitle>{subtitle}</Subtitle>
      </Titles>
      <ToolbarSpace />
      <Field>
        <Icon icon={search} size={16} />
        <Placeholder><Tr>Search</Tr></Placeholder>
      </Field>
    </Toolbar>
  );
};
