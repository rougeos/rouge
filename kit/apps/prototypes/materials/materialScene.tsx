// A surface of the Materials entry (T061) in its frame, with its name under it.
import type { FC, ReactNode } from "react";
import { tiwi } from "@rouge-kit/style";
import type { Text } from "@rouge-kit/intl";
import { Column } from "@rouge-kit/components";

//
// Constants.
//

export const SCENE_W = 580, SCENE_H = 330;

//
// Props.
//

interface MaterialSceneProps {
  readonly title: Text;
  readonly testID: string;
  readonly children: ReactNode;
}

//
// Style.
//

const Layout = tiwi(Column)`
  gap-2
`;

const Frame = tiwi.view`
  relative
  overflow-hidden
  rounded-xl
  corner-continuous
  border-hairline
  border-line-1
`;

const Title = tiwi.text`
  text-xs
  font-semibold
  text-secondary
`;

//
// Component.
//

export const MaterialScene: FC<MaterialSceneProps> = props => {
  const { title, testID, children } = props;

  return (
    <Layout>
      <Frame testID={testID} style={{ w: SCENE_W, h: SCENE_H }}>{children}</Frame>
      <Title>{title}</Title>
    </Layout>
  );
};
