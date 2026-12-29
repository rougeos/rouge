// What the sign-in window draws around the network's page (T2161): the network's name and the page's
// address, over the place of the page, outside the page's reach. The page is drawn by nobody yet: a
// page of a network's has no business in a program with the desktop's rights (T2054).
import type { FC } from "react";
import { Column, WindowFrame } from "@rouge-kit/components";
import { t, type Text } from "@rouge-kit/intl";
import { tiwi } from "@rouge-kit/style";
import { shownAddress } from "./signInAddress.ts";
import { signInName } from "./signInName.ts";

//
// Props.
//

interface SignInFrameProps {
  /** The Wi-Fi network's name as its owner wrote it. Undefined: a cable. */
  readonly name: string | undefined;
  /** Where the page is, as the page's program says it. */
  readonly address: string;
  /** In a window of its own, not drawn as one on a canvas. */
  readonly isAppWindow: boolean;
  readonly onClose: () => void;
}

//
// Constants.
//

export const SIGN_IN_TITLE: Text = t`Network Sign-In`;

//
// Style.
//

const Head = tiwi(Column)`
  shrink-0
  items-center
  gap-0.5
  px-4
  py-2
  border-b-hairline
  border-line-2
`;

const Name = tiwi.text`
  max-w-full
  text-xs
  font-semibold
  text-primary
  truncate-fade
`;

const Address = tiwi.text`
  max-w-full
  text-xs
  text-secondary
  whitespace-normal
  text-center
`;

const PagePlace = tiwi.view`
  flex-1
  min-h-0
  bg-white
`;

//
// Component.
//

export const SignInFrame: FC<SignInFrameProps> = props => {
  const { name, address, isAppWindow, onClose } = props;
  const network = name === undefined ? t`Wired Network` : signInName(name) ?? t`Unnamed Network`;
  const where = shownAddress(address) ?? t`Unknown Address`;

  return (
    <WindowFrame title={SIGN_IN_TITLE} isAppWindow={isAppWindow} width={720} height={560} testID="sign-in" onClose={onClose}>
      <Head role="none">
        <Name testID="sign-in-network">{String(network)}</Name>
        <Address testID="sign-in-address">{String(where)}</Address>
      </Head>
      <PagePlace testID="sign-in-page" />
    </WindowFrame>
  );
};
