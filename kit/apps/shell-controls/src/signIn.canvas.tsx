// The sign-in window's frame on the canvas (T2161), with made-up networks: an ordinary one, one whose
// name and address are made to mislead, and a cable. The page's place is empty.
import { entry } from "@rouge-kit/canvas";
import { SignInFrame } from "./signInFrame.tsx";

//
// Constants.
//

const OPTIONS = { group: "Desktop/Network sign-in", size: "content" } as const;

const nothing = () => undefined;

//
// Entries.
//

export const Cafe = entry("A network's sign-in", () => (
  <SignInFrame name="Corner Cafe" address="http://192.0.2.1/" isAppWindow={false} onClose={nothing} />
), OPTIONS);

export const Long = entry("A long name and a long address", () => (
  <SignInFrame
    name={"Free Airport Wi-Fi\n\u202Eofficial and secure, please sign in here"}
    address="https://accounts.example.com.sign-in.secure.a-very-long-name-that-goes-on.and-on-and-on.example.net/login?next=1"
    isAppWindow={false}
    onClose={nothing}
  />
), OPTIONS);

export const Cable = entry("By cable", () => (
  <SignInFrame name={undefined} address="http://[2001:db8::7]/" isAppWindow={false} onClose={nothing} />
), OPTIONS);
