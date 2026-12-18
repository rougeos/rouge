// example:start
import type { FC } from "react";
import { Icon, Row } from "@rouge-kit/components";
import { folder, star } from "@rouge-kit/icons";
import { tiwi } from "@rouge-kit/style";

//
// Style.
//

const Layout = tiwi(Row)`
  items-center
  gap-3
`;

//
// Component.
//

export const Icons: FC = () => {
  return (
    <Layout>
      <Icon icon={folder} />
      <Icon icon={folder} isFilled className="text-accent" />
      <Icon icon={star} size={24} stroke={1.5} label="Favorite" />
    </Layout>
  );
};
// example:end
