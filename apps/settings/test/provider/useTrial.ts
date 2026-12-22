// The test host talks only to the bundled fixture beside it.
import { useEffect, useRef, useState } from "react";
import { controller, onClosing } from "@rouge-kit/react";
import { openSession } from "./session.mjs";

export const useTrial = controller(function useTrial() {
  const [state, setState] = useState({ isChecked: false, status: "loading" });
  const peer = useRef<ReturnType<typeof openSession> | undefined>(undefined);
  useEffect(() => {
    const session = openSession(setState, process.env.TRIAL_SCENARIO);
    peer.current = session;
    const dispose = onClosing(session.close);
    return () => {
      dispose();
      session.close();
      peer.current = undefined;
    };
  }, []);

  return { isChecked: state.isChecked, status: state.status, change: (value: boolean) => peer.current?.change(value) };
});
