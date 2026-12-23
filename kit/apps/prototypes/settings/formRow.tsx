// One setting's row (LOCAL, for T279: "form row" and "labeled content"). `panels`: the label at
// the start with its description under it in the secondary ink, the control at the end, a
// hairline above every row but the first, at least 40 pt tall. `form`: the label in a column of
// its own, ending against the control, the description under the control (the classic form).
// A row a search result led to is marked: a tint of the accent behind it until the next press,
// with nothing moving.
import { useContext, type FC, type ReactNode } from "react";
import { tiwi } from "@rouge-kit/style";
import { Column, Row } from "@rouge-kit/components";
import { PaneLookContext } from "./paneLook.ts";

//
// Props.
//

interface FormRowProps {
  readonly label: string;
  readonly description: string | undefined;
  readonly isFirst?: boolean;
  readonly isMarked?: boolean;
  /** The control stands under the label, full width (a chooser of pictures, a list). */
  readonly isWide?: boolean;
  /** The description says that something went wrong, in the danger color. */
  readonly isWarning?: boolean;
  readonly testID: string;
  readonly children: ReactNode;
}

//
// Style.
//

const Layout = tiwi(Row)`
  items-center
  gap-3
  self-stretch
  min-h-10
  py-2

  ${{
    rule: `
      border-t
      border-line-0
    `,
    wide: `
      flex-col
      items-stretch
    `,
    top: "items-start",
    marked: `
      rounded-lg
      corner-continuous
      bg-accent-tint
      -mx-3
      px-3
    `,
  }}
`;

const Texts = tiwi(Column)`
  gap-0.5

  ${{
    place: {
      panels: `
        grow
        shrink
      `,
      form: `
        shrink-0
        w-[180px]
        items-end
      `,
    },
  }}
`;

const Label = tiwi.text`
  text-xs
  text-primary
  whitespace-normal
`;

const Description = tiwi.text`
  text-[12px]
  leading-[16px]
  whitespace-normal

  ${{
    tone: {
      plain: "text-secondary",
      warning: "text-danger",
    },
  }}
`;

const Control = tiwi(Column)`
  gap-1

  ${{
    place: {
      panels: `
        shrink-0
        items-end
      `,
      form: `
        grow
        shrink
        items-start
      `,
      wide: `
        shrink
        items-stretch
      `,
    },
  }}
`;

//
// Component.
//

export const FormRow: FC<FormRowProps> = props => {
  const { label, description, isFirst, isMarked, isWide, isWarning, testID, children } = props;
  const look = useContext(PaneLookContext);
  const isPanels = look === "panels";
  const tone = isWarning ? "warning" : "plain";

  return (
    <Layout role="group" aria-label={label} testID={testID} $rule={isPanels && !isFirst} $wide={isWide && isPanels} $top={!isPanels} $marked={isMarked}>
      <Texts role="none" $place={isPanels ? "panels" : "form"}>
        <Label>{label}</Label>
        {description != null && isPanels ? <Description $tone={tone}>{description}</Description> : null}
      </Texts>
      <Control role="none" $place={!isPanels ? "form" : isWide ? "wide" : "panels"}>
        {children}
        {description != null && !isPanels ? <Description $tone={tone}>{description}</Description> : null}
      </Control>
    </Layout>
  );
};
