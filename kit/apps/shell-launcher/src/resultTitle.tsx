// The title over a part of what the panel lists: "Apps", an app's name, a menu's title.
import type { FC, ReactNode } from "react";
import { tiwi } from "@rouge-kit/style";

//
// Props.
//

interface ResultTitleProps {
  readonly children: ReactNode;
}

//
// Style.
//

const Layout = tiwi.text`
  h-7
  px-2.5
  pt-1.5
  text-xs
  font-semibold
  text-secondary-material
  truncate
`;

//
// Component.
//

export const ResultTitle: FC<ResultTitleProps> = props => {
  const { children } = props;

  return <Layout role="none">{children}</Layout>;
};
