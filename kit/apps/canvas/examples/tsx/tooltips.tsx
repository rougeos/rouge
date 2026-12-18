// example:start
import type { FC } from "react";
import { IconButton, Row, Tooltip } from "@rouge-kit/components";
import { share, star } from "@rouge-kit/icons";
import { tiwi } from "@rouge-kit/style";

//
// Style.
//

const Layout = tiwi(Row)`
  items-center
  gap-2
`;

//
// Component.
//

export const Tooltips: FC = () => {
  return (
    <Layout>
      <Tooltip label="Share">
        <IconButton icon={share} label="Share" />
      </Tooltip>
      <Tooltip label="Add to Favorites" shortcut="Mod+D" side="bottom">
        <IconButton icon={star} label="Add to Favorites" />
      </Tooltip>
    </Layout>
  );
};
// example:end
