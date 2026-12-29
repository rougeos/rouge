// The window of a network's sign-in page (T2161; the owner on T607: "Yes, like macOS"): it is there by
// itself while the network asks and the person has not closed it. A program mounts it once: the
// desktop's, or the setup of a new computer. Nothing mounts it until the page's half is there.
//
// The window is never made full screen, keeps no place or size, and takes no saved sign-in.
import type { FC } from "react";
import { Window } from "@rouge-kit/react";
import { SIGN_IN_TITLE, SignInFrame } from "./signInFrame.tsx";
import { useSignIn } from "./useSignIn.ts";

//
// Constants.
//

const SIZE = { width: 720, height: 560 };

//
// Component.
//

export const SignInWindow: FC = () => {
  const { page, name, close } = useSignIn();

  return page === undefined ? undefined : (
    <Window title={SIGN_IN_TITLE} initialSize={SIZE} isRestorable={false} onClose={close}>
      <SignInFrame name={name} address={page} isAppWindow onClose={close} />
    </Window>
  );
};
