// An app that updates, as Software's Updates page shows it (T1925, T508): the ring takes the place
// of the row's button, turning until the size is known and then filling. The page and its downloads
// are made up.
import { useEffect, useState, type FC } from "react";
import { entry, isSnapshot } from "@rouge-kit/canvas";
import { chartColumnIncreasing, compass, libraryBig, refreshCw } from "@rouge-kit/icons";
import { tiwi } from "@rouge-kit/style";
import { Button } from "./button.tsx";
import { Column } from "./column.tsx";
import { Row } from "./row.tsx";
import { Sidebar } from "./sidebar.tsx";
import { Spinner } from "./spinner.tsx";
import { Switch } from "./switch.tsx";
import { Toolbar, ToolbarTitle } from "./toolbar.tsx";
import { WindowContent } from "./windowContent.tsx";
import { WindowFrame } from "./windowFrame.tsx";

//
// Types.
//

type Stage = "available" | "waiting" | "preparing" | "downloading" | "updated";

interface App {
  readonly name: string;
  /** The color of the plain square that stands for its icon. */
  readonly color: string;
  readonly stage: Stage;
  readonly share: number;
  /** The whole has been shown for one report. */
  readonly isHeld?: boolean;
}

//
// Constants.
//

const START: readonly App[] = [
  { name: "Tally", color: "#3b8f6b", stage: "downloading", share: 0.42 },
  { name: "Waveform", color: "#7a5bb5", stage: "waiting", share: 0 },
  { name: "Paperplane", color: "#3d74c9", stage: "updated", share: 1 },
  { name: "Star Atlas", color: "#3a4266", stage: "available", share: 0 },
  { name: "Flicker", color: "#b8643c", stage: "available", share: 0 },
];

/** The shares a download reports, one every half second, uneven as they come. */
const JUMPS = [3, 5, 9, 10, 13, 15, 19, 21, 22, 26, 29, 31, 34, 35, 39, 41, 44, 46, 50, 51, 54, 58,
  60, 61, 64, 66, 70, 73, 74, 76, 80, 83, 85, 89, 90, 93, 95, 98, 100].map(percent => percent / 100);

/** Milliseconds between two steps of a job, and as many times that when slower. */
const STEP = 500;
const SLOWER = 3;

const PAGES = [{
  id: "main",
  items: [
    { id: "discover", label: "Discover", icon: compass },
    { id: "chart", label: "Top Apps", icon: chartColumnIncreasing },
    { id: "library", label: "Library", icon: libraryBig },
    { id: "updates", label: "Updates", icon: refreshCw },
  ],
}];

//
// Style.
//

const Desk = tiwi(Column)`
  items-center
  gap-4
  p-6
`;

const Body = tiwi(Row)`
  w-full
  h-full
  min-h-0
`;

const Rail = tiwi(Column)`
  w-[190px]
  shrink-0
  h-full
`;

const Page = tiwi(Column)`
  w-full
  gap-4
  px-6
  py-5
`;

const Header = tiwi(Row)`
  items-center
  gap-3
`;

const Heading = tiwi.text`
  grow
  text-[30px]
  leading-9
  text-primary
  font-bold
`;

const Tile = tiwi(Row)`
  items-center
  gap-3
  p-3
  rounded-xl
  corner-continuous
  bg-fill-1
`;

const Logo = tiwi.view`
  size-11
  shrink-0
  rounded-xl
  corner-continuous
`;

const Copy = tiwi(Column)`
  flex-1
  min-w-0
  gap-0.5
`;

const Name = tiwi.text`
  text-[15px]
  leading-5
  font-semibold
  text-primary
`;

const Words = tiwi.text`
  text-[13px]
  leading-[18px]
  text-secondary
  tabular-nums
`;

/** Where the row's button is, and the ring centered in its place: as wide as the button. */
const Action = tiwi(Row)`
  w-[61px]
  h-8
  shrink-0
  items-center
  justify-center
`;

const Controls = tiwi(Row)`
  items-center
  gap-6
`;

//
// Component.
//

/** The apps, and the first of the queued ones moved on by one step. */
const step = (apps: readonly App[]): readonly App[] => {
  const job = apps.find(app => app.stage === "downloading" || app.stage === "preparing")
    ?? apps.find(app => app.stage === "waiting");
  if (job === undefined) {
    return apps;
  }
  const share = JUMPS.find(jump => jump > job.share) ?? 1;
  const next: App = job.stage === "waiting" ? { ...job, stage: "preparing" }
    : job.stage === "preparing" ? { ...job, stage: "downloading", share: JUMPS[0]! }
    : job.share < 1 ? { ...job, share }
    : job.isHeld ? { ...job, stage: "updated" }
    : { ...job, isHeld: true };
  return apps.map(app => app === job ? next : app);
};

const words = (app: App) => app.stage === "available" ? "Update available"
  : app.stage === "waiting" ? "Waiting"
  : app.stage === "preparing" ? "Preparing"
  : app.stage === "downloading" ? `Updating, ${Math.round(app.share * 100)}%`
  : "Updated";

const Updates: FC = () => {
  const [apps, setApps] = useState(START);
  const [isSlower, setIsSlower] = useState(false);
  const isBusy = apps.some(app => app.stage !== "available" && app.stage !== "updated");

  useEffect(() => {
    if (!isBusy || isSnapshot()) {
      return;
    }
    const timer = setInterval(() => setApps(step), isSlower ? STEP * SLOWER : STEP);
    return () => clearInterval(timer);
  }, [isBusy, isSlower]);

  // Only one that still has its button joins the queue; the others are as they are.
  const update = (name?: string) => setApps(all => {
    const queued = all.map(app => app.stage === "available" && (name === undefined || app.name === name)
      ? { ...app, stage: "waiting" as const } : app);
    // With nothing under way the first starts at once.
    return all.some(app => app.stage === "preparing" || app.stage === "downloading") ? queued : step(queued);
  });

  return (
    <Desk>
      <WindowFrame title="Software" layout="unified" width={760} height={620} testID="updates"
        toolbar={<Toolbar label="Software"><ToolbarTitle title="Software" /></Toolbar>}>
        <Body>
          <Rail><Sidebar label="Browse" sections={PAGES} selected="updates" rowHeight={32} topInset={12} className="flex-1" /></Rail>
          <WindowContent>
            <Page>
              <Header>
                <Heading role="heading">Updates</Heading>
                <Button variant="primary" isDisabled={!apps.some(app => app.stage === "available")}
                  onPress={() => update()} testID="update-all">Update All</Button>
              </Header>
              {apps.map(app => (
                <Tile key={app.name}>
                  <Logo style={{ fill: app.color }} />
                  <Copy>
                    <Name>{app.name}</Name>
                    <Words>{words(app)}</Words>
                  </Copy>
                  <Action>
                    {app.stage === "available" ? <Button onPress={() => update(app.name)} testID={`update-${app.name}`}>Update</Button>
                      : app.stage === "updated" ? undefined
                      : <Spinner size={32} tone="accent" isImmediate label={`Updating ${app.name}`}
                          value={app.stage === "downloading" ? app.share : undefined} testID={`ring-${app.name}`} />}
                  </Action>
                </Tile>
              ))}
            </Page>
          </WindowContent>
        </Body>
      </WindowFrame>
      <Controls>
        <Switch isChecked={isSlower} onChange={setIsSlower}>Slower</Switch>
        <Button onPress={() => setApps(START)} testID="again">Start Again</Button>
      </Controls>
    </Desk>
  );
};

//
// Entries.
//

export const UpdatesPage = entry("Spinner: progress", () => <Updates />, { group: "Components/Spinner", size: [808, 708], moving: true });
