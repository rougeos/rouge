// Whose shortcuts follow: an app's, or the desktop's.
import type { FC, ReactNode } from "react";
import { Row } from "@rouge-kit/components";
import type { Text } from "@rouge-kit/intl";
import { tiwi } from "@rouge-kit/style";

//
// Props.
//

interface ShortcutsHeaderProps {
  readonly name: Text;
  readonly icon: ReactNode;
}

//
// Style.
//

const Layout = tiwi(Row)`
  items-center
  shrink-0
  h-8
  gap-2.5
  px-2.5
`;

const IconRoom = tiwi(Row)`
  items-center
  justify-center
  shrink-0
  w-[22px]
`;

const Name = tiwi.text`
  grow
  w-0
  text-sm
  font-semibold
  text-primary
  truncate
`;

//
// Component.
//

export const ShortcutsHeader: FC<ShortcutsHeaderProps> = props => {
  const { name, icon } = props;

  return (
    <Layout role="none">
      <IconRoom role="none">{icon}</IconRoom>
      <Name role="none">{name}</Name>
    </Layout>
  );
};
