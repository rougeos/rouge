import { useEffect, useState } from "react";
import { controller } from "@rouge-kit/react";
import {
  current, keyboard, useSystemValue, useSystemWrite,
  type AddedMethod, type KeyboardSettings, type KeyboardWrite, type SystemRefusal, type SystemValue,
} from "@rouge-kit/system";

//
// Types.
//

/** `late`: not confirmed after some seconds. The words may be gone all the same, with the request still in the file;
 *  the desktop acts on it again at the next sign-in. */
export type Forgetting = "none" | "pending" | "late" | "done";

export interface KeyboardChanges {
  readonly onAdd: (method: AddedMethod) => void;
  /** One place up or down. */
  readonly onMove: (method: AddedMethod, by: -1 | 1) => void;
  readonly onRemove: (method: AddedMethod) => void;
  readonly onForget: () => void;
}

export interface KeyboardController {
  /** The subscription alone confirms what is saved. */
  readonly value: SystemValue<KeyboardSettings>;
  readonly refusal: SystemRefusal | undefined;
  readonly forgetting: Forgetting;
  /** The first typing method was added while this page was open: apps opened before it can't take it. A layout they
   *  all take. */
  readonly hasFirst: boolean;
  /** Undefined while nothing can be changed. */
  readonly changes: KeyboardChanges | undefined;
}

//
// Constants.
//

// The desktop ends the typing program within a second, and then removes one folder.
const LATE_MS = 5000;

//
// Controller.
//

export const useKeyboard = controller(function useKeyboard(): KeyboardController {
  const value = useSystemValue(keyboard.settings);
  const { set, isPending, refusal } = useSystemWrite(keyboard.settings);
  const [forgetting, setForgetting] = useState<Forgetting>("none");
  const [hasFirst, setHasFirst] = useState(false);
  const isForgetting = value.kind === "value" ? value.value.isForgettingWords : undefined;

  // The desktop takes the request out of the file once the words are gone. A value that is not known says neither.
  useEffect(() => {
    if (isForgetting === false) {
      setForgetting(was => was === "none" ? "none" : "done");
    }
    if (!isForgetting) return;
    setForgetting("pending");
    const late = setTimeout(() => setForgetting("late"), LATE_MS);
    return () => clearTimeout(late);
  }, [isForgetting]);

  // A new reading can arrive before the page renders it. A press belongs to the old reading.
  function write(next: KeyboardWrite) {
    if (current(keyboard.settings) !== value) return false;
    set(next);
    return true;
  }

  const methods = value.kind === "value" ? value.value.methods : [];
  const changes: KeyboardChanges | undefined = value.kind !== "value" || isPending ? undefined : {
    onAdd: method => {
      if (write({ methods: [...methods, method] }) && "typing" in method && !methods.some(other => "typing" in other)) {
        setHasFirst(true);
      }
    },
    onMove: (method, by) => {
      const from = methods.indexOf(method);
      const to = from + by;
      if (from >= 0 && to >= 0 && to < methods.length) {
        write({ methods: methods.toSpliced(from, 1).toSpliced(to, 0, method) });
      }
    },
    onRemove: method => write({ methods: methods.filter(other => other !== method) }),
    onForget: () => write({ isForgettingWords: true }),
  };

  return { value, refusal, forgetting, hasFirst, changes };
});
