// Sending the owner's answer to a task's question, for the choice (choice.tsx). The answer is
// written by the writer the app's root gives (tools/task answer in the app; the canvas has one
// that refuses). Nothing is shown ahead of the file: the send lasts from the press until the
// file's text changes (the watch brought the answer in), or until the writer fails, with its
// one-line reason. A controller (kit/docs/app-structure.md).
import { useState } from "react";
import { controller } from "@rouge-kit/react";
import type { Answerer } from "./choice.ts";

/** An answer: an option chosen, a written answer, or both. */
export interface Answer {
  readonly option?: number;
  readonly text?: string;
}

export interface TaskAnswerController {
  /** There is a writer: without one the form cannot send. */
  readonly canSend: boolean;
  readonly isSending: boolean;
  /** Why the last send failed, as the writer said it. */
  readonly error: string | undefined;
  readonly send: (answer: Answer) => void;
  readonly clearError: () => void;
}

export const useTaskAnswer = controller(function useTaskAnswer(tid: string, raw: string, onAnswer: Answerer | undefined): TaskAnswerController {
  // The file's text when Send was pressed: the send lasts while the file is unchanged.
  const [sentFrom, setSentFrom] = useState<string | undefined>(undefined);
  const [error, setError] = useState<string | undefined>(undefined);
  const isSending = sentFrom !== undefined && sentFrom === raw;

  const send = (answer: Answer) => {
    if (!onAnswer || isSending) {
      return;
    }
    setError(undefined);
    setSentFrom(raw);
    onAnswer(tid, { option: answer.option, text: answer.text }).then(
      // Nothing changes on success: the send ends when the file has the answer.
      () => {},
      (e: unknown) => {
        setSentFrom(undefined);
        setError(e instanceof Error ? e.message : String(e));
      },
    );
  };

  return { canSend: !!onAnswer, isSending, error, send, clearError: () => setError(undefined) };
});
