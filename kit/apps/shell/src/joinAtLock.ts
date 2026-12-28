// A saved network that the person presses on at the locked screen is joined by the desktop's program (T2219),
// as the locked screen's own asks nothing of a service that changes something. One word goes back, and no name.
import { isJoinFailure } from "@rouge-kit/shell-controls/wifiModel";
import { sayJoins, watchJoin } from "@rouge-kit/shell-feed";
import { network } from "@rouge-kit/system";

export const joinAtLock = (): void => {
  let latest = 0;
  watchJoin(id => {
    const press = ++latest;
    void network.joinSaved(id).then(result => {
      if (press === latest) {
        sayJoins(isJoinFailure(result) ? "failed" : "done");
      }
    });
  });
};
