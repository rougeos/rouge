// T2987. How the software of each listed environment stands before any press, kept current while it is
// being downloaded. The service is asked nothing more where the list says every image is there, as one
// that says nothing of setup does. Kit's followed list reads about once a second during a download and
// not otherwise; the Terminal's sandbox has no file to follow, so a return to the window reads again.
import { useContext, useLayoutEffect, useState } from "react";
import { addWindowSignalListener, controller, onClosing, SurfaceContext } from "@rouge-kit/react";
import { current, watch } from "@rouge-kit/system";
import type { DevelopmentEnvironments, EnvironmentSetup } from "@rouge-kit/system/environments";

//
// Types.
//

export type EnvironmentSetups = Pick<DevelopmentEnvironments, "list" | "refresh">;

interface Listed {
  readonly id: string;
  readonly needsDownload?: boolean;
}

//
// Controller.
//

export const useEnvironmentSetups = controller(function useEnvironmentSetups<Host extends Listed>(
  source: EnvironmentSetups | undefined,
  listed: readonly Host[],
  /** The environment whose download a press is following: that wait reads for itself. */
  pressed: string | undefined,
) {
  const surface = useContext(SurfaceContext);
  const [setups, setSetups] = useState<ReadonlyMap<string, EnvironmentSetup>>(new Map());
  // What was there at the reading of that list. An older reading cannot say that one has gone.
  const [reading, setReading] = useState<{ readonly of: readonly Host[]; readonly ids: ReadonlySet<string> }>();
  const isFollowed = listed.some(host => host.needsDownload && host.id !== pressed);

  useLayoutEffect(() => {
    if (!source || !isFollowed) {
      return;
    }
    let isOver = false;
    const unwatch = watch(source.list, () => {
      const now = current(source.list);
      // A reading that failed is made again by Kit: keep what was last said until then.
      if (isOver || now.kind === "unknown") {
        return;
      }
      const environments = now.kind === "value" && now.value.kind === "read" ? now.value.environments : undefined;
      setSetups(new Map(environments?.map(one => [one.id, one.setup])));
      setReading(environments && { of: listed, ids: new Set(environments.map(one => one.id)) });
    });
    // A listener is told at once where the focus is already: the watch has just begun a reading.
    let isOld = true;
    const unfocus = surface && addWindowSignalListener(({ kind }) => {
      if (kind === "focus" && !isOld) {
        void source.refresh();
      }
    }, surface);
    isOld = false;
    function stop() {
      if (!isOver) {
        isOver = true;
        unfocus?.();
        unwatch();
      }
    }
    const forget = onClosing(stop);
    return () => {
      forget();
      stop();
    };
  }, [source, listed, isFollowed, surface]);

  const environments = listed.flatMap<Host & { readonly setup?: EnvironmentSetup }>(host => {
    if (!host.needsDownload) {
      return [host];
    }
    if (reading?.of === listed && !reading.ids.has(host.id)) {
      return [];
    }
    const setup = setups.get(host.id);
    return [setup ? { ...host, setup, needsDownload: setup.kind !== "ready" } : host];
  });

  /** What a press's own wait heard, or nothing where that is known no longer. */
  function record(id: string, setup: EnvironmentSetup | undefined) {
    setSetups(before => {
      const after = new Map(before);
      if (setup) {
        after.set(id, setup);
      } else {
        after.delete(id);
      }
      return after;
    });
  }

  return { environments, record };
});
