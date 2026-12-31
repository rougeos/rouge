// The panel's words when a typed text finds nothing.
import type { FC } from "react";
import { Column } from "@rouge-kit/components";
import { Tr } from "@rouge-kit/intl";
import { tiwi } from "@rouge-kit/style";

//
// Props.
//

interface NoResultsProps {
  readonly testID: string;
}

//
// Style.
//

const Layout = tiwi(Column)`
  grow
  w-full
  items-center
  justify-center
`;

const Label = tiwi.text`
  text-sm
  text-secondary-material
`;

//
// Component.
//

export const NoResults: FC<NoResultsProps> = props => {
  const { testID } = props;

  return (
    <Layout role="none">
      <Label role="status" testID={testID}><Tr>No Results</Tr></Label>
    </Layout>
  );
};
