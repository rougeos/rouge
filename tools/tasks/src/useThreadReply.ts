// Sending the owner's message in a task's thread, for the composer (threadComposer.tsx). Written by
// the writer the app's root gives (tools/task thread owner in the app and in the focused canvas;
// the canvas's entries have one that refuses). Nothing is drawn ahead of the file: the send lasts
// from the press until the file's text changes (the message is in), or until the writer fails,
// with its one-line reason. A controller (kit/docs/app-structure.md).
import { useState } from "react";
import { controller } from "@rouge-kit/react";
import type { Replier } from "./thread.ts";

export interface ThreadReplyController {
  /** There is a writer: without one the composer cannot send. */
  readonly canSend: boolean;
  readonly isSending: boolean;
  /** Why the last send failed, as the writer said it. */
  readonly error: string | undefined;
  /** Sends the text; resolves true once the writer has written it (the composer then clears). */
  readonly send: (text: string) => Promise<boolean>;
}

export const useThreadReply = controller(function useThreadReply(tid: string, raw: string, onReply: Replier | undefined): ThreadReplyController {
  // The file's text when Send was pressed: the send lasts while the file is unchanged.
  const [sentFrom, setSentFrom] = useState<string | undefined>(undefined);
  const [error, setError] = useState<string | undefined>(undefined);
  const isSending = sentFrom !== undefined && sentFrom === raw;

  const send = (text: string): Promise<boolean> => {
    if (!onReply || isSending || !text.trim()) {
      return Promise.resolve(false);
    }
    setError(undefined);
    setSentFrom(raw);
    return onReply(tid, text.trim()).then(
      () => true,
      (e: unknown) => {
        setSentFrom(undefined);
        setError(e instanceof Error ? e.message : String(e));
        return false;
      },
    );
  };

  return { canSend: !!onReply, isSending, error, send };
});
