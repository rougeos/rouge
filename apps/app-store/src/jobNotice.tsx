import { useEffect, useMemo, type FC } from "react";
import { Icon, Row } from "@rouge-kit/components";
import { triangleAlert } from "@rouge-kit/icons";
import { t, Tr } from "@rouge-kit/intl";
import { tiwi } from "@rouge-kit/style";
import { appsServiceError } from "@rouge-kit/system";
import type { StoreActionsController } from "./useStoreActions.ts";
import type { StoreUpdatesController } from "./useStoreUpdates.ts";

//
// Props.
//

interface JobNoticeProps {
  readonly controller: StoreActionsController | StoreUpdatesController;
  /** The service says that the removed app is still open. */
  readonly isStillOpen: boolean;
  /** Nothing is left to update, so a result that was not seen no longer matters. */
  readonly isUpToDate: boolean;
}

//
// Style.
//

const Message = tiwi.text`
  text-[14px]
  leading-5
  text-secondary
  whitespace-normal
`;

const Failure = tiwi(Row)`
  items-start
  gap-1.5
  w-[260px]
`;

const Problem = tiwi.text`
  text-[14px]
  leading-5
  text-danger
  whitespace-normal
  flex-1
  min-w-0
`;

//
// Component.
//

// The presses whose failure has been announced: coming back to the page does not say it again.
const announced = new WeakSet<object>();

export const JobNotice: FC<JobNoticeProps> = props => {
  const { controller, isStillOpen, isUpToDate } = props;
  const { request } = controller;
  const job = controller.job ?? ("joined" in controller ? controller.joined : undefined);
  const reply = request?.reply.kind;
  const cancellation = request?.cancelReply?.kind;
  // The job can be missing for a moment after it was accepted. Missing once the request is
  // over, its result is not known.
  const isUnseen = reply === "done" && !job && !request?.isPending;
  const message = job?.step === "failed"
    ? job.error === "BadSignature" ? t`Software couldn’t verify a package signature.`
    : job.error === "Offline" ? t`You’re offline. Try again when you’re connected.`
    : job.error === "NoRoom" ? t`There isn’t enough space on the disk. Free up space, then try again.`
    : t`Software couldn’t finish the operation.`
    : job?.step === "cancelled" ? t`Canceled.`
    : job?.step === "done" ? job.kind !== "remove" ? undefined
    : isStillOpen ? t`App removed. It’s still open and goes away when you close it.` : t`App removed.`
    : cancellation === "sending" || cancellation === "done" ? t`Canceling…`
    : cancellation ? t`Software couldn’t confirm cancellation. The job may continue.`
    : reply === "unknown" || isUnseen
    ? isUpToDate ? undefined : t`Software couldn’t confirm the result. Reload to check before trying again.`
    : reply === "notSent" || reply === "failed" ? t`Software couldn’t start the operation. Reload to check the app.`
    : reply === "sending" ? t`Sending request…`
    : undefined;
  // The reply is the press's own, and stays as the request is revised.
  const failure = job?.step === "failed" ? request?.reply : undefined;
  const wasAnnounced = useMemo(() => !!failure && announced.has(failure), [failure]);
  // Only a line that stayed was heard: the page is drawn anew while it rereads.
  useEffect(() => {
    if (!failure) return;
    const heard = setTimeout(() => announced.add(failure), 1000);
    return () => clearTimeout(heard);
  }, [failure]);
  const role = wasAnnounced ? undefined : "status";
  // An install that did not happen says so where it cannot be missed. A new reason is one line
  // here; one that this Software does not know reads as the last.
  const refusal = request?.reply.kind === "failed" ? appsServiceError(request.reply.error) : undefined;
  const error = job?.step === "failed" ? job.error : refusal;
  const isNotInstalled = !!request && "kind" in request && request.kind === "install" &&
    (job?.step === "failed" || request.reply.kind === "failed" || request.reply.kind === "notSent");
  if (isNotInstalled) {
    const copy = error === "AlreadyInstalled" ? t`This app is already installed.`
      : error === "OtherSource" ? t`You have this app from another source. Manage it in Library.`
      : error === "InImage" ? t`This app comes with the system.`
      : undefined;
    if (copy) return <Message role={role}>{copy}</Message>;
    const reason = error === "BadSignature" ? t`Software couldn’t verify a package signature.`
      : error === "Offline" ? t`You’re offline. Try again when you’re connected.`
      : error === "NoRoom" ? t`There isn’t enough space on the disk. Free up space, then try again.`
      : t`Couldn’t install this app.`;
    return (
      <Failure role={role}>
        <Icon icon={triangleAlert} size={16} className="text-danger" />
        <Problem>{reason} <Tr>Nothing was installed.</Tr></Problem>
      </Failure>
    );
  }
  return message && <Message role={role}>{message}</Message>;
};
