// The desktop's program tells the compositor which apps' windows may be pictured for the next start
// (T426): the rule (sayPictured.ts) with the feed and the system helper, from the moment the
// compositor says that it keeps pictures.
import { sayOfPictures, watchKeepsPictures } from "@rouge-kit/shell-feed";
import { current, watch } from "@rouge-kit/system";
import { picturedApps } from "@rouge-kit/system/pictured-apps";
import { sayPictured } from "./sayPictured.ts";

export const sayWhichArePictured = (): void => {
  const told = sayPictured(sayOfPictures);
  const begin = () => {
    watch(picturedApps, () => told(current(picturedApps)));
    told(current(picturedApps));
  };
  if (watchKeepsPictures(begin).now) {
    begin();
  }
};
