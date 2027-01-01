// The Open With dialog in a window of its own, for open_with.py: as it ships, and not in a canvas's
// preview, where its hold on presses and its opening focus are off. It comes once the file OW_GO is
// there, and says each answer on the error stream.
import { existsSync } from "node:fs";
import { useEffect, useState, type FC } from "react";
import { render } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import type { OpenWithApp, OpenWithAsked, OpenWithFile, OpenWithLinkApp } from "../../src/openWith.ts";
import { OpenWithDialog } from "../../src/openWithDialog.tsx";

//
// Constants.
//

const app = (name: string): OpenWithApp => ({ id: `org.example.${name}`, name, icon: undefined });
const linkApp = (id: string, name: string | undefined): OpenWithLinkApp => ({ id, name, source: "Flathub", icon: undefined, canOpen: true });
const numbered = (count: number) => Array.from({ length: count }, (_, i) => i + 1);

const FILE: OpenWithFile = {
  kind: "file", fileName: "Lease.pdf", fileCount: 1, fileType: "PDF Document",
  suggested: [app("Books"), app("Preview"), app("Quill")], others: [app("Browser"), app("Player")],
  defaultId: undefined, defaultFrom: undefined, isDefaultGone: false, isUnreadable: false,
};

// About as many as a machine has, the person's default far down.
const MANY: readonly OpenWithApp[] = numbered(150).map(i => app(`App${String(i).padStart(3, "0")}`));

const CASES: Readonly<Record<string, OpenWithAsked>> = {
  file: FILE,
  many: { ...FILE, suggested: MANY.slice(0, 20), others: MANY.slice(20), defaultId: MANY[119]!.id, defaultFrom: "person" },
  link3: { kind: "link", isKept: true, browser: "Browser", scheme: "example", apps: [linkApp("org.example.Studio", "Studio"), linkApp("org.example.Beta", "Beta"), linkApp("org.example.Helper", undefined)] },
  link1: { kind: "link", isKept: true, browser: "Browser", scheme: "example", apps: [linkApp("org.example.Studio", "Studio")] },
  link12: { kind: "link", isKept: true, browser: "Browser", scheme: "example", apps: numbered(12).map(i => linkApp(`org.example.App${i}`, `Example ${i}`)) },
};

//
// Style.
//

const Page = tiwi.view`
  w-full
  h-full
  bg-window-content
`;

//
// Component.
//

const Trial: FC = () => {
  const [isAsking, setIsAsking] = useState(false);

  useEffect(() => {
    const timer = setInterval(() => {
      if (existsSync(process.env.OW_GO!)) {
        clearInterval(timer);
        setIsAsking(true);
      }
    }, 20);
    return () => clearInterval(timer);
  }, []);

  const answer = (said: string) => {
    console.error(`ow-said: ${said}`);
    setIsAsking(false);
  };

  return (
    <Page>
      {isAsking ? (
        <OpenWithDialog
          asked={CASES[process.env.OW_CASE!]!}
          onOpen={(id, isAlways) => answer(`open ${id} ${isAlways ? "always" : "once"}`)}
          onCancel={() => answer("cancel")}
        />
      ) : undefined}
    </Page>
  );
};

render(<Trial />);
