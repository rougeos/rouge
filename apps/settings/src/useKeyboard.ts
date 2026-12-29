import { useEffect, useLayoutEffect, useRef, useState } from "react";
import { controller } from "@rouge-kit/react";
import {
  current, useSystemValue, useSystemWrite, type AddedMethod, type keyboard, type KeyboardSettings,
  type KeyboardWrite, type SystemRefusal, type SystemValue,
} from "@rouge-kit/system";

//
// Types.
//

export type Forgetting = "none" | "pending" | "late" | "done";

export interface KeyboardChanges {
  readonly onAdd: (method: AddedMethod) => void;
  readonly onMove: (method: AddedMethod, by: -1 | 1) => void;
  readonly onRemove: (method: AddedMethod) => void;
  readonly onAskForget: (() => void) | undefined;
}

export interface KeyboardController {
  readonly value: SystemValue<KeyboardSettings>;
  readonly refusal: SystemRefusal | undefined;
  readonly forgetRefusal: SystemRefusal | undefined;
  readonly forgetting: Forgetting;
  /** The first typing method was added while this page was open. Earlier apps may need to reopen. */
  readonly hasFirst: boolean;
  readonly changes: KeyboardChanges | undefined;
  readonly onCancelForget: () => void;
  readonly onConfirmForget: (() => void) | undefined;
}

//
// Constants.
//

export const TYPING_METHODS = ["korean", "pinyin"];
export const MAX_METHODS = 16;
const LATE_MS = 5000;

//
// Controller.
//

export const useKeyboard = controller(function useKeyboard(source: typeof keyboard.settings): KeyboardController {
  const value = useSystemValue(source);
  const { set, isPending, refusal } = useSystemWrite(source);
  const active = useRef<KeyboardChanges | undefined>(undefined);
  const [beforeEdit, setBeforeEdit] = useState<SystemValue<KeyboardSettings>>();
  const [first, setFirst] = useState<string>();
  const [question, setQuestion] = useState<SystemValue<KeyboardSettings>>();
  const [forgetting, setForgetting] = useState<Forgetting>("none");
  const hasSeenRequest = useRef(false);
  const isForgetting = value.kind === "value" ? value.value.isForgettingWords : undefined;
  const methods = value.kind === "value" ? value.value.methods : [];
  const hasFirst = first !== undefined && methods.some(method => "typing" in method && method.typing === first);
  const forgetRefusal = beforeEdit === undefined ? refusal : undefined;

  // The helper confirms the file write. Only the desktop clearing a known request confirms deletion.
  useEffect(() => {
    if (forgetRefusal) {
      hasSeenRequest.current = false;
      setForgetting("none");
    } else if (isForgetting === true) {
      hasSeenRequest.current = true;
      setForgetting("pending");
    } else if (isForgetting === false && hasSeenRequest.current && !isPending) {
      hasSeenRequest.current = false;
      setForgetting("done");
    }
  }, [isForgetting, isPending, forgetRefusal]);

  useEffect(() => {
    if (forgetting !== "pending") return;
    const late = setTimeout(() => setForgetting("late"), LATE_MS);
    return () => clearTimeout(late);
  }, [forgetting]);

  useEffect(() => {
    if (first && !hasFirst && !isPending && (beforeEdit !== value || refusal)) setFirst(undefined);
  }, [first, hasFirst, isPending, beforeEdit, value, refusal]);

  // Edits replace the whole list. Wait for a fresh reading before editing again, even if the helper
  // has already acknowledged the write. An old menu or two presses in one turn cannot reuse it.
  const canEdit = value.kind === "value" && !isPending && (beforeEdit !== value || !!refusal);
  const canForget = isForgetting === false && forgetting !== "pending";
  function write(next: KeyboardWrite) {
    if (!changes || active.current !== changes || current(source) !== value) return false;
    active.current = undefined;
    setBeforeEdit("methods" in next ? value : undefined);
    set(next);
    return true;
  }

  const changes: KeyboardChanges | undefined = !canEdit ? undefined : {
    onAdd: method => {
      if (methods.length >= MAX_METHODS) return;
      if ("typing" in method && !TYPING_METHODS.includes(method.typing)) return;
      if (methods.some(other => "typing" in method
        ? "typing" in other && other.typing === method.typing
        : "layout" in other && other.layout === method.layout && (other.variant ?? "") === (method.variant ?? ""))) return;
      if (write({ methods: [...methods, method] }) && "typing" in method && !methods.some(other => "typing" in other)) {
        setFirst(method.typing);
      }
    },
    onMove: (method, by) => {
      const from = methods.indexOf(method);
      const to = from + by;
      if (from >= 0 && to >= 0 && to < methods.length) {
        write({ methods: methods.toSpliced(from, 1).toSpliced(to, 0, method) });
      }
    },
    onRemove: method => {
      const index = methods.indexOf(method);
      if (index >= 0) write({ methods: methods.toSpliced(index, 1) });
    },
    onAskForget: canForget ? () => setQuestion(value) : undefined,
  };
  useLayoutEffect(() => {
    active.current = changes;
    return () => {
      active.current = undefined;
    };
  }, [changes]);

  return {
    value, refusal: beforeEdit === undefined ? undefined : refusal, forgetRefusal, forgetting, hasFirst, changes,
    onCancelForget: () => setQuestion(undefined),
    onConfirmForget: changes && canForget && question === value ? () => {
      setQuestion(undefined);
      if (write({ isForgettingWords: true })) setForgetting("pending");
    } : undefined,
  };
});
