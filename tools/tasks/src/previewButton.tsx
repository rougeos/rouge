// The button that opens a task's preview (preview.ts): "Open Preview" for a canvas entry or the
// website of a branch, "Open Page" for a web page, with one line under it saying what it opens or
// what it is doing (being built, open, failed and why; a page's address missing on this machine).
// A page opens in the window a website does, and says the same while it does; one on claude.ai
// opens in the browser (preview.ts).
// Opening, and what the preview is doing, are its controller's, useTaskPreview
// (kit/docs/app-structure.md).
import type { FC } from "react";
import { tiwi } from "@rouge-kit/style";
import { Button, Row } from "@rouge-kit/components";
import type { Previewer } from "./preview.ts";
import { plural, t, Tr, type Text } from "@rouge-kit/intl";
import { useTaskPreview } from "./useTaskPreview.ts";

//
// Props.
//

interface PreviewButtonProps {
  readonly tid: string;
  /** The task's `preview` field. */
  readonly preview: string;
  readonly now: Date;
  readonly testID: string;
  readonly onPreview: Previewer | undefined;
}

//
// Style.
//

const Layout = tiwi(Row)`
  items-center
  w-full
  gap-3
`;

const Line = tiwi.text`
  grow
  w-0
  whitespace-normal
  text-xs

  ${{
    tone: {
      quiet: "text-secondary",
      problem: "text-danger",
    },
  }}
`;

//
// Component.
//

export const PreviewButton: FC<PreviewButtonProps> = props => {
  const { tid, preview, now, testID, onPreview } = props;
  const { target, status, canOpen, isOpening, error, open } = useTaskPreview(tid, preview, onPreview);
  if (!target) {
    return null;
  }
  const isBusy = isOpening || status.state === "building" || status.state === "starting";
  const line = ((): Text => {
    if (error !== undefined) {
      return t`Could not open: ${error}`;
    }
    if (!canOpen && status.state === "closed") {
      return t`The canvas does not open previews: open the app with dev/open-mac.`;
    }
    switch (status.state) {
      case "building": {
        const left = Math.ceil((status.since + status.estimate - now.getTime() / 1000) / 60);
        if (target.kind !== "canvas") {
          return left >= 1
            ? t`Building the website, about ${plural(left, { one: "# minute", other: "# minutes" })} left`
            : t`Building the website, a little longer than expected`;
        }
        return left >= 1
          ? t`Building the branch's native module, about ${plural(left, { one: "# minute", other: "# minutes" })} left`
          : t`Building the branch's native module, a little longer than expected`;
      }
      case "starting":
        return t`Opening…`;
      case "open":
        return t`Open in a window of its own, in the Dock`;
      case "failed":
        return t`Could not open: ${status.reason}`;
      case "ready":
        if (target.kind !== "page") return "";
        return status.host === undefined
          ? t`Opens “${target.name}” from a project on this machine, in a window of its own`
          : t`Opens “${target.name}” on ${status.host}`;
      case "missing":
        return target.kind === "page" ? t`The address of “${target.name}” is not on this machine` : "";
      default: {
        if (target.kind === "page") return "";
        if (target.kind === "web" && target.route === "/") return t`Opens the website from ${target.branch}, in a window of its own`;
        if (target.kind === "web") return t`Opens ${target.route} of the website from ${target.branch}, in a window of its own`;
        const entries = target.entries.join(", ");
        return t`Opens ${entries} from ${target.branch}, in a window of its own`;
      }
    }
  })();
  const isProblem = error !== undefined || status.state === "failed" || status.state === "missing";

  return (
    <Layout role="group" testID={testID}>
      <Button isDisabled={!canOpen || isBusy} testID={`${testID}-open`} onPress={open}>
        {target.kind === "page" ? <Tr>Open Page</Tr> : <Tr>Open Preview</Tr>}
      </Button>
      <Line role="status" $tone={isProblem ? "problem" : "quiet"} testID={`${testID}-line`}>{line}</Line>
    </Layout>
  );
};
