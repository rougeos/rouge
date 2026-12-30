// The password's field in clear glass, live (T2742): the library's own input over a pane that blurs what is
// behind it, with the button for Return and the line under it. It takes the keys and the pointer, and checks
// what is sent against the word below, so that the states can be gone through by hand.
import { useEffect, useState, type FC } from "react";
import { Pressable, Preview, TextInput } from "@rouge-kit/components";
import { arrowBigUpDash, arrowRight } from "@rouge-kit/icons";
import { Icon } from "@rouge-kit/components";
import { GlassLook, LockGlass } from "@rouge-kit/lock-look";
import { tiwi } from "@rouge-kit/style";
import { strings } from "./strings.ts";

//
// Constants.
//

/** The one password that passes; anything else is refused. */
export const PASSES = "open";
const CHECK_MS = 1500;
const PASSED_MS = 2000;

//
// Props.
//

export type LiveHint = "none" | "capsLock" | "howToType";
export type LiveCheck = "ready" | "checking" | "refused" | "passed";

interface LockLiveFieldProps {
  readonly hint: LiveHint;
  readonly hasRing: boolean;
  /** Nothing can be typed now, as while a wait runs. */
  readonly isClosed: boolean;
  /** For pictures: drawn with the focus, with this typed, in this state. */
  readonly still?: { readonly hasKeys: boolean; readonly typed: string; readonly check: LiveCheck };
}

//
// Style.
//

const Layout = tiwi.view`
  flex
  flex-col
  w-[248px]
  items-center
  gap-2
`;

const Place = tiwi.view`
  relative
  w-full
`;

// The button for Return, which takes no focus: a press on it sends, and the field keeps the keys, as on the
// locked screen, where the field never loses them to it.
const Send = tiwi(Pressable)`
  flex
  items-center
  justify-center
  w-5
  h-5
  rounded-full
  bg-fill-2
  text-primary
  active:bg-fill-4
  disabled:opacity-disabled
`;

const Line = tiwi.view`
  flex
  flex-row
  h-5
  justify-center
`;

const Pill = tiwi.view`
  flex
  flex-row
  items-center
  gap-1.5
  h-5
  px-2.5
  rounded-full
  bg-black/55
  text-white
`;

const Said = tiwi.text`
  text-xs
  font-medium
  text-white
`;

//
// Component.
//

export const LockLiveField: FC<LockLiveFieldProps> = props => {
  const { hint, hasRing, isClosed, still } = props;
  const [typed, setTyped] = useState(still?.typed ?? "");
  const [check, setCheck] = useState<LiveCheck>(still?.check ?? "ready");
  const [sent, setSent] = useState("");
  const isChecking = check === "checking";
  const [hasFocus, setHasFocus] = useState(false);

  useEffect(() => {
    if (still || (check !== "checking" && check !== "passed")) {
      return undefined;
    }
    const timer = setTimeout(() => {
      setCheck(check === "passed" ? "ready" : sent === PASSES ? "passed" : "refused");
      setTyped("");
    }, check === "passed" ? PASSED_MS : CHECK_MS);
    return () => clearTimeout(timer);
  }, [check, sent, still]);

  const send = () => {
    if (typed !== "" && !isChecking) {
      setSent(typed);
      setCheck("checking");
    }
  };
  const message = isClosed ? strings.tooMany(30)
    : isChecking ? strings.checking
    : check === "refused" ? strings.refused
    : check === "passed" ? strings.unlocked("Ada")
    : hint === "capsLock" ? strings.capsLock
    : hint === "howToType" ? "Click or press Escape to enter your password."
    : undefined;
  const input = (
    <TextInput
      label={strings.passwordFor("Ada Brennan")}
      placeholder={strings.password}
      value={typed}
      size="large"
      variant={hasRing ? "glassRing" : "glass"}
      isSecure
      isInvalid={check === "refused"}
      isDisabled={isClosed}
      forceState={still?.hasKeys ? ["focus"] : undefined}
      trailing={(
        <Send label={strings.submit} isFocusable={false} isDisabled={typed === "" || isChecking || isClosed} testID="lock-submit" onPress={send}>
          <Icon icon={arrowRight} size={12} stroke={1.75} />
        </Send>
      )}
      testID="lock-live-field"
      onChange={next => {
        if (!isChecking) {
          setTyped(next);
          setCheck("ready");
        }
      }}
      onSubmit={send}
      onFocusChange={setHasFocus}
      onCancel={() => setTyped("")}
    />
  );

  return (
    <Layout role="none" appearance="dark">
      {/* A press in here leaves the keys where they are. */}
      <Place role="none" isFloatingPanel>
        {/* The field's pane, clear glass as the owner first saw it. */}
        <GlassLook.Provider value={{ version: "clear", isOpaque: false, isStrong: false }}>
          <LockGlass isField isFocused={still ? still.hasKeys : hasFocus && !isClosed} />
        </GlassLook.Provider>
        {still ? <Preview>{input}</Preview> : input}
      </Place>
      <Line role="none">
        {message === undefined ? undefined : (
          <Pill role="none">
            {message === strings.capsLock ? <Icon icon={arrowBigUpDash} size={14} stroke={2} /> : undefined}
            <Said>{message}</Said>
          </Pill>
        )}
      </Line>
    </Layout>
  );
};
