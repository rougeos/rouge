// The round of T1128: the icons in Files' list, its columns and its grid. The knobs compare the size in
// a row and today's drawing with the repaired one.
import { entry, knob, useKnobs } from "@rouge-kit/canvas";
import { FileListRound } from "./fileListRound.tsx";

export const InAList = entry("File icons: in a list", () => {
  const knobs = useKnobs({ size: knob("20", ["16", "18", "20"]), drawing: knob("repaired", ["today", "repaired"]) });
  return <FileListRound size={Number(knobs.size)} isToday={knobs.drawing === "today"} />;
}, { group: "Prototypes/File icons", size: "content", padding: 0 });
