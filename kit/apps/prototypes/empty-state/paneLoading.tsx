// A pane whose content is not known yet (T951): nothing for the first 300 ms, then a small busy
// sign. An answer that comes sooner is all that is seen.
import type { FC } from "react";
import { Column, Icon } from "@rouge-kit/components";
import { loaderCircle } from "@rouge-kit/icons";
import { t } from "@rouge-kit/intl";
import { tiwi } from "@rouge-kit/style";

//
// Props.
//

interface PaneLoadingProps {
  /** Off only where a canvas entry shows the sign itself, standing still. */
  readonly shouldWait: boolean;
  readonly testID: string;
}

//
// Style.
//

const Layout = tiwi(Column)`
  items-center
  justify-center
  w-full
  h-full
`;

const Sign = tiwi.view`
  text-secondary

  ${{
    waiting: `
      motion-appear
      enter-fade
      enter-delay-300
    `,
  }}
`;

const Turning = tiwi(Icon)`
  animate-spin
`;

//
// Component.
//

export const PaneLoading: FC<PaneLoadingProps> = props => {
  const { shouldWait, testID } = props;

  return (
    <Layout role="status" aria-label={t`Loading`} testID={testID}>
      <Sign role="none" $waiting={shouldWait} testID={`${testID}-sign`}><Turning icon={loaderCircle} size={16} /></Sign>
    </Layout>
  );
};
