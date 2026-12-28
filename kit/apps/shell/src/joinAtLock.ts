// A saved network that the person presses on at the locked screen is joined by the desktop's program (T2219),
// as the locked screen's own asks nothing of a service that changes something. One word goes back, and no name.
import { isJoinFailure } from "@rouge-kit/shell-controls/wifiModel";
import { sayJoins, watchJoin } from "@rouge-kit/shell-feed";
import { network } from "@rouge-kit/system";

export const joinAtLock = (): void => {
  watchJoin((id, number) => {
    void network.joinSaved(id).then(result => sayJoins(isJoinFailure(result) ? "failed" : "done", number));
  });
};
