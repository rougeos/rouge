// A group of settings (LOCAL, for T279: "group box" and "sections in forms"; the framework has no
// such control yet, so the look is built here and listed in AREAS.md's last section). Its title
// above in the primary ink (fewer shades of gray), its rows on a rounded panel of fill-1 with a
// hairline between them, a footnote under it in the secondary ink. In the `form` look there is
// no panel: the rows stand on the page.
import { useContext, type FC, type ReactNode } from "react";
import { tiwi } from "@rouge-kit/style";
import { Column } from "@rouge-kit/components";
import { PaneLookContext } from "./paneLook.ts";

//
// Props.
//

interface FormGroupProps {
  readonly title: string | undefined;
  readonly footnote: string | undefined;
  readonly testID: string;
  readonly children: ReactNode;
}

//
// Style.
//

const Layout = tiwi(Column)`
  gap-1.5
  w-full
`;

const Title = tiwi.text`
  text-xs
  font-semibold
  text-primary
  px-1
`;

const Panel = tiwi(Column)`
  w-full

  ${{
    panel: `
      rounded-lg
      corner-continuous
      bg-fill-1
      px-3
    `,
  }}
`;

const Footnote = tiwi.text`
  text-[12px]
  leading-[16px]
  text-secondary
  whitespace-normal
  px-1
`;

//
// Component.
//

export const FormGroup: FC<FormGroupProps> = props => {
  const { title, footnote, testID, children } = props;
  const look = useContext(PaneLookContext);

  return (
    <Layout role="group" aria-label={title} testID={testID}>
      {title != null ? <Title role="heading">{title}</Title> : null}
      <Panel role="none" $panel={look === "panels"}>{children}</Panel>
      {footnote != null ? <Footnote>{footnote}</Footnote> : null}
    </Layout>
  );
};
