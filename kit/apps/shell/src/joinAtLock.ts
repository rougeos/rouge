// A saved network that the person presses on at the locked screen is joined by the desktop's program (T2219),
// as the locked screen's own asks nothing of a service that changes something. One word goes back, and no name.
import { sayJoins, watchJoin, type JoinEnd, type JoinOrder } from "@rouge-kit/shell-feed";
import { isUnconnected, network } from "@rouge-kit/system";

/** Whether that one may be joined by somebody who has no password for the computer, as things are now. One with a
 *  password of its own proves that it is the saved one. One without does not: anybody can put up another of its
 *  name. The computer joins such a one by itself where it is on none, so there it may be, and nowhere else. */
async function mayJoin(savedId: string): Promise<boolean> {
  const saved = (await network.saved())?.find(n => n.savedId === savedId);
  if (saved?.security !== "open") {
    return saved !== undefined;
  }
  const state = await network.stateNow();
  return saved.isJoinedByItself && state !== undefined && isUnconnected(state);
}

async function join({ savedId, isLate }: JoinOrder): Promise<JoinEnd> {
  if (!await mayJoin(savedId) || isLate()) {
    return "failed";
  }
  return (await network.joinSaved(savedId)).kind === "done" ? "done" : "failed";
}

export const joinAtLock = (): void => {
  watchJoin(order => {
    void join(order).catch(() => "failed" as const).then(end => sayJoins(end, order.number));
  });
};
