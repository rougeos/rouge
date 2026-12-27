// The system menu, the question before a session ends and the wait for an app (T2200, T933), over
// a desktop with work on it. The bar, the menu and the dialog are the desktop's own components; the
// windows, the apps, the people and everything that happens are made up. LibreOffice Writer stands
// for an app that is not ours and has not been saved: its question is drawn as an app might draw it.
import { useEffect, useMemo, useRef, useState, type FC } from "react";
import { inflateSync } from "node:zlib";
import { entry, knob, setKnobs, useKnobs } from "@rouge-kit/canvas";
import { image } from "@rouge-kit/icons";
import { Button, Column, Dialog, Icon, Preview, ProgressBar, Row, SegmentedControl, useAppIcon, WindowFrame } from "@rouge-kit/components";
import { addKeyListener, decodedImage, fake, Fakes, native, type DecodedImage, type Fake, type HostNode } from "@rouge-kit/react";
import { useDoNotDisturb, useHasNewNotices } from "@rouge-kit/shell-notices";
import { tiwi } from "@rouge-kit/style";
import { FILES_ICON, ICON_SIDE, STORE_ICON } from "./approvedIcons.ts";
import { PLAIN_BAR } from "./barShape.ts";
import { SessionCover } from "./sessionCover.tsx";
import { SessionQuestionDialog } from "./sessionQuestion.tsx";
import { TopBar } from "./topBar.tsx";
import { useAppName } from "./useAppName.ts";
import { useBattery } from "./useBattery.ts";
import { useClock } from "./useClock.ts";
import { useDesktops } from "./useDesktops.ts";
import { useFocusedApp } from "./useFocusedApp.ts";
import { useSessionEnd, type SessionQuestion, type SessionWaiting, type UnfinishedWork } from "./useSessionEnd.ts";
import { useSystemMenu, type SessionEnd, type SystemMenuRow } from "./useSystemMenu.ts";

//
// Types.
//

type Case = "nothing" | "copying" | "several" | "unsaved" | "someoneElse" | "update" | "failed" | "sleepHeld";
type Show = "desktop" | "menu" | "chosen" | "waiting";

/** What the desktop is doing, after what was chosen. */
interface Stage {
  readonly question: SessionQuestion | undefined;
  readonly waiting: SessionWaiting | undefined;
  readonly begun: SessionEnd | undefined;
  /** The screen is dark for a sleep or a lock: what it says. */
  readonly away: string | undefined;
  readonly note: string | undefined;
}

//
// Constants.
//

const CASES: Readonly<Record<Case, string>> = {
  nothing: "Nothing unfinished",
  copying: "One app is working",
  several: "Several, one stuck",
  unsaved: "An unsaved document",
  someoneElse: "Someone else signed in",
  update: "Firmware update",
  failed: "It fails",
  sleepHeld: "Sleep is held",
};
const CASE_ORDER = Object.keys(CASES) as Case[];
const SHOWS: readonly { value: Show; label: string }[] = [
  { value: "desktop", label: "Desktop" },
  { value: "menu", label: "Menu Open" },
  { value: "chosen", label: "After Choosing" },
  { value: "waiting", label: "After Wait" },
];
const ROWS: readonly { value: SessionEnd | "sleep"; label: string }[] = [
  { value: "restart", label: "Restart" },
  { value: "shutDown", label: "Shut Down" },
  { value: "signOut", label: "Sign Out" },
  { value: "sleep", label: "Sleep" },
];

/** Never opened: the entry stands in for the reading of them. */
const iconOf = (name: string) => ({ folder: "/usr/share/icons", file: name, stamp: "1" });

const FILES: UnfinishedWork = { id: "com.rougeos.Files", name: "Files", icon: iconOf("files"), summaries: ["Copying 214 photos"] };
const SEVERAL: readonly UnfinishedWork[] = [
  FILES,
  { id: "com.rougeos.Software", name: "Software", icon: iconOf("store"), summaries: ["Updating 3 apps"] },
  { id: "org.example.Converter", name: "Converter", icon: undefined, summaries: ["Converting a video"], isNotResponding: true },
];

const QUIET: Stage = { question: undefined, waiting: undefined, begun: undefined, away: undefined, note: undefined };

/** What a row does in a case. */
const stageOf = (kind: Case, row: SystemMenuRow): Stage => {
  if (row === "about" || row === "settings") {
    return { ...QUIET, note: row === "about" ? "Opens Settings at About. It comes with the Settings app." : "Opens Settings. It comes with the Settings app." };
  }
  if (row === "lock") {
    return { ...QUIET, away: "The lock screen" };
  }
  if (row === "sleep") {
    return kind === "sleepHeld" ? { ...QUIET, question: { kind: "sleepRefused", apps: [] } } : { ...QUIET, away: "Locked, then asleep" };
  }
  const isWholeComputer = row !== "signOut";
  if (kind === "copying" || kind === "several") {
    return { ...QUIET, question: { kind: "unfinished", end: row, apps: kind === "copying" ? [FILES] : SEVERAL, hasOthers: false } };
  }
  if (kind === "unsaved") {
    return { ...QUIET, waiting: { end: row, appName: "LibreOffice Writer" } };
  }
  if (kind === "someoneElse" && isWholeComputer) {
    return { ...QUIET, question: { kind: "signedIn", end: row, people: ["Marie Laurent"], more: 0, administrators: ["Alex Morgan"] } };
  }
  if (kind === "update" && isWholeComputer) {
    return { ...QUIET, question: { kind: "held", end: row, lines: [{ who: "Firmware updates", why: "The computer’s firmware is being updated" }] } };
  }
  if (kind === "failed") {
    return { ...QUIET, question: { kind: "failed", end: row } };
  }
  return { ...QUIET, begun: row };
};

/** One of the approved icons (kit/design/app-icons), from its pixels. */
function picture(packed: string): DecodedImage {
  const decoded = decodedImage({ width: ICON_SIDE, height: ICON_SIDE, rgba: inflateSync(Buffer.from(packed, "base64")) });
  if (decoded.kind !== "decoded") {
    throw new Error(`the icon's pixels are refused: ${decoded.kind}`);
  }
  return decoded.image;
}

const asked = (kind: Case): readonly SessionEnd[] => {
  if (kind === "copying" || kind === "several") {
    return ["restart", "shutDown", "signOut"];
  }
  return kind === "someoneElse" || kind === "update" ? ["restart", "shutDown"] : [];
};

//
// Style.
//

const Page = tiwi(Column)`
  gap-3
`;

const ScreenBox = tiwi.view`
  relative
  flex
  flex-col
  w-[1463px]
  h-[915px]
  overflow-hidden
  bg-black
`;

const Area = tiwi.view`
  relative
  shrink-0
  h-[887px]
  rounded-[16px]
  corner-continuous
  overflow-hidden
  bg-linear-to-br
  from-[#3d4a5c]
  via-[#5b4a6b]
  to-[#8a6a52]
`;

const FilesPlace = tiwi.view`
  absolute
  top-[72px]
  start-[96px]
`;

const WriterPlace = tiwi.view`
  absolute
  top-[150px]
  start-[640px]
`;

const FilesBody = tiwi(Column)`
  grow
  gap-1
  p-3
`;

const FileRow = tiwi(Row)`
  items-center
  gap-2
  h-6
`;

const FileName = tiwi.text`
  grow
  text-xs
  text-primary
`;

const FileSize = tiwi.text`
  text-xs
  text-secondary
`;

const Copying = tiwi(Column)`
  gap-1
  pt-3
`;

const WriterBody = tiwi.view`
  relative
  flex
  flex-col
  grow
  gap-3
  px-12
  py-8
`;

const Paragraph = tiwi.text`
  text-xs
  text-primary
  whitespace-normal
`;

const Signature = tiwi.input`
  text-xs
  text-primary
`;

const Dark = tiwi(Column)`
  absolute
  inset-0
  items-center
  justify-center
  bg-black
`;

const DarkText = tiwi.text`
  text-xs
  text-white/60
`;

const Controls = tiwi(Row)`
  flex-wrap
  items-center
  gap-4
`;

const Note = tiwi.text`
  text-xs
  text-secondary
  whitespace-normal
  w-[1463px]
`;

//
// Component.
//

const Desk: FC<{ readonly kind: Case; readonly show: Show; readonly row: SessionEnd | "sleep" }> = props => {
  const { kind, show, row } = props;
  const [stage, setStage] = useState<Stage>(() => {
    const after = stageOf(kind, row);
    if (show === "waiting" && after.question?.kind === "unfinished") {
      return { ...QUIET, waiting: { end: after.question.end, appName: after.question.apps[0]?.name ?? "" } };
    }
    return show === "chosen" ? after : QUIET;
  });
  const icons = useMemo(() => new Map([["files", picture(FILES_ICON)], ["store", picture(STORE_ICON)]]), []);
  // The key into the bar. The real one is the compositor's; here the letter has the keyboard, and
  // gets it back when the menu closes. A field takes Escape itself, so the letter hands the key on.
  const [menuRequest, setMenuRequest] = useState(0);
  const letter = useRef<HostNode>(null);
  useEffect(() => addKeyListener((k) => {
    if (k.ctrl && !k.repeat && (k.key === "Escape" || k.key === ".")) {
      setMenuRequest((n) => n + 1);
    }
  }), []);
  // After the menu has given the keyboard to its own title.
  const giveBack = () => setTimeout(() => letter.current && native.focus(letter.current), 0);
  const cancel = () => setStage(QUIET);
  const fakes: readonly Fake[] = [
    fake(useSystemMenu, () => ({ personName: "Alex Morgan", canLock: true, asked: asked(kind), choose: (chosen: SystemMenuRow) => setStage(stageOf(kind, chosen)) })),
    fake(useSessionEnd, () => ({
      question: stage.question,
      waiting: stage.waiting,
      begun: stage.begun,
      confirm: () => {
        const { question } = stage;
        if (question?.kind === "unfinished") {
          setStage({ ...QUIET, waiting: { end: question.end, appName: question.apps[0]?.name ?? "" } });
        } else if (question?.kind === "failed" || question?.kind === "signedIn") {
          setStage({ ...QUIET, begun: question.end });
        }
      },
      cancel,
      endAnyway: () => setStage({ ...QUIET, begun: stage.question && "end" in stage.question ? stage.question.end : stage.waiting?.end }),
    })),
    fake(useAppIcon, (icon) => ({ image: icon && icons.get(icon.file) })),
    fake(useDesktops, () => ({ row: { all: [1], inSight: 1 }, go: () => undefined })),
    fake(useFocusedApp, () => ({ app: { appId: "org.example.Writer", title: "Letter to the Landlord" } })),
    fake(useAppName, () => ({ name: "LibreOffice Writer" })),
    fake(useClock, () => ({ now: Date.UTC(2026, 0, 15, 16, 40), offset: 0 })),
    fake(useBattery, () => ({ battery: { level: 82, state: "discharging" } })),
    fake(useDoNotDisturb, () => ({ isOn: false, set: () => undefined })),
    fake(useHasNewNotices, () => false),
  ];

  return (
    <Page>
      <ScreenBox role="none">
        <Fakes fakes={fakes}>
          <TopBar key={show} shape={PLAIN_BAR} isSystemMenuOpen={show === "menu"} systemMenuRequest={menuRequest} onSystemMenuClose={giveBack} />
          <Area role="none">
            <FilesPlace role="none">
              <WindowFrame title="Photos" isActive={false} width={620} height={400}>
                <FilesBody role="none">
                  {[["Harbor at dusk.jpg", "4.2 MB"], ["Lighthouse.jpg", "3.8 MB"], ["Market stalls.jpg", "5.1 MB"], ["Old bridge.jpg", "4.6 MB"], ["Ferry crossing.jpg", "3.9 MB"]].map(([name, size]) => (
                    <FileRow key={name} role="none">
                      <Icon icon={image} isFilled className="text-secondary" />
                      <FileName>{name}</FileName>
                      <FileSize>{size}</FileSize>
                    </FileRow>
                  ))}
                  {kind === "copying" || kind === "several" ? (
                    <Copying role="none">
                      <ProgressBar label="Copying 214 photos" value={0.4} />
                      <FileSize>Copying 214 photos to Backup Disk</FileSize>
                    </Copying>
                  ) : undefined}
                </FilesBody>
              </WindowFrame>
            </FilesPlace>
            <WriterPlace role="none">
              <WindowFrame title="Letter to the Landlord" width={640} height={520}>
                <WriterBody role="none">
                  <Paragraph>Dear Ms. Okafor,</Paragraph>
                  <Paragraph>The kitchen window has not closed properly since the start of the month. The lower hinge is loose, and rain comes in when the wind is from the west.</Paragraph>
                  <Paragraph>Could someone look at it before the weather turns? I am at home on Tuesdays and Friday mornings.</Paragraph>
                  <Signature ref={letter} testID="letter" aria-label="Letter" defaultValue="With thanks, " autoFocus keys={["Escape"]} onKeyDown={(e) => e.ctrl && setMenuRequest((n) => n + 1)} />
                  {kind === "unsaved" && stage.waiting ? (
                    <Dialog
                      title="Save Changes?"
                      description="“Letter to the Landlord” has changes that are not saved."
                      confirmLabel="Save"
                      alternate={{ label: "Don’t Save", onPress: () => setStage({ ...QUIET, begun: stage.waiting?.end }) }}
                      onConfirm={() => setStage({ ...QUIET, begun: stage.waiting?.end })}
                      onCancel={cancel}
                    />
                  ) : undefined}
                </WriterBody>
              </WindowFrame>
            </WriterPlace>
          </Area>
          <SessionQuestionDialog />
          <SessionCover />
          {stage.away ? (
            <Dark role="none" takesPointer>
              <DarkText>{stage.away}</DarkText>
            </Dark>
          ) : undefined}
        </Fakes>
      </ScreenBox>
      {stage.note ? <Note>{stage.note}</Note> : undefined}
      <Controls role="none">
        <Button size="small" onPress={cancel}>Back to the Desktop</Button>
      </Controls>
    </Page>
  );
};

//
// Entries.
//

export const Session = entry("System menu and the end of a session", () => {
  const k = useKnobs({
    case: knob<Case>("copying", CASE_ORDER),
    show: knob<Show>("desktop", ["desktop", "menu", "chosen", "waiting"]),
    chosen: knob<SessionEnd | "sleep">("restart", ["restart", "shutDown", "signOut", "sleep"]),
  });
  return (
    <Preview>
      <Page>
        <Desk key={`${k.case} ${k.show} ${k.chosen}`} kind={k.case} show={k.show} row={k.chosen} />
        <Controls role="none">
          <SegmentedControl label="Case" size="small" options={CASE_ORDER.map((c) => ({ value: c, label: CASES[c] }))} value={k.case} onChange={(v) => setKnobs({ case: v })} />
          <SegmentedControl label="Show" size="small" options={[...SHOWS]} value={k.show} onChange={(v) => setKnobs({ show: v })} />
          <SegmentedControl label="Chosen" size="small" options={[...ROWS]} value={k.chosen} onChange={(v) => setKnobs({ chosen: v })} />
        </Controls>
        <Note>Control-Escape, the proposed key, opens the menu; Escape gives the keyboard back to the letter. Control and the period do the same, if your computer keeps Control-Escape for itself.</Note>
      </Page>
    </Preview>
  );
}, { group: "Desktop/Menu bar", size: "content" });
