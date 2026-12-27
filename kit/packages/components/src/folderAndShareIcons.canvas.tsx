// Icons: folder and share (compare), for the owner to choose (T179). The folder after the
// reference app's taller folder (its body one unit taller, the bottom line at 21) beside Lucide's,
// folder-plus on the same taller body (shipped), and what the same unit would do to folder-open
// (shown, not shipped). Then the share candidates, each in a toolbar beside the other icons it
// sits with (sidebar, back, forward, the new folder, search) at 14, 16 and 20 pt, in icon buttons
// and bare, outline and filled. Thin lines mark the taller folder's ink top and bottom (y 2 and 22
// on the 24 grid) and its body's top (ink 5). Light and dark come from the canvas's appearance.
import type { FC } from "react";
import { entry } from "@rouge-kit/canvas";
import { tiwi } from "@rouge-kit/style";
import { chevronLeft, chevronRight, folder, folderOpen, folderPlus, panelLeft, search, share, type Icon as IconData } from "@rouge-kit/icons";
import { Icon } from "./icon.tsx";
import { Row } from "./row.tsx";
import { Column } from "./column.tsx";

//
// Constants.
//

type Drawn = IconData & { f?: string };

/** Lucide 1.92.0's folder and its twin, the folder until T179. */
const LUCIDE_FOLDER: Drawn = { name: "folder (Lucide)", o: "M20 20a2 2 0 0 0 2 -2V8a2 2 0 0 0 -2 -2h-7.9a2 2 0 0 1 -1.69 -0.9L9.6 3.9A2 2 0 0 0 7.93 3H4a2 2 0 0 0 -2 2v13a2 2 0 0 0 2 2Z", f: "M4 21L20 21Q23 21 23 18L23 8Q23 5 20 5L12.1 5Q11.545 5.005 11.245 4.55L10.429 3.341Q9.546 2 7.93 2L4 2Q1 2 1 5L1 18Q1 21 4 21Z" };
/** Lucide 1.92.0's folder-plus and its twin, the new folder until T179. */
const LUCIDE_FOLDER_PLUS: Drawn = { name: "folder-plus (Lucide)", o: "M12 10v6 M9 13h6 M20 20a2 2 0 0 0 2 -2V8a2 2 0 0 0 -2 -2h-7.9a2 2 0 0 1 -1.69 -0.9L9.6 3.9A2 2 0 0 0 7.93 3H4a2 2 0 0 0 -2 2v13a2 2 0 0 0 2 2Z", f: "M20 21Q23 21 23 18L23 8Q23 5 20 5L12.1 5Q11.545 5.005 11.245 4.55L10.429 3.341Q9.546 2 7.93 2L4 2Q1 2 1 5L1 18Q1 21 4 21L20 21ZM13 10L13 12L15 12Q15.098 12 15.195 12.019Q15.292 12.038 15.383 12.076Q15.474 12.114 15.556 12.169Q15.637 12.223 15.707 12.293Q15.777 12.363 15.831 12.444Q15.886 12.526 15.924 12.617Q15.962 12.708 15.981 12.805Q16 12.902 16 13Q16 13.098 15.981 13.195Q15.962 13.292 15.924 13.383Q15.886 13.474 15.831 13.556Q15.777 13.637 15.707 13.707Q15.637 13.777 15.556 13.831Q15.474 13.886 15.383 13.924Q15.292 13.962 15.195 13.981Q15.098 14 15 14L13 14L13 16Q13 16.098 12.981 16.195Q12.962 16.292 12.924 16.383Q12.886 16.474 12.831 16.556Q12.777 16.637 12.707 16.707Q12.637 16.777 12.556 16.831Q12.474 16.886 12.383 16.924Q12.292 16.962 12.195 16.981Q12.098 17 12 17Q11.902 17 11.805 16.981Q11.708 16.962 11.617 16.924Q11.526 16.886 11.444 16.831Q11.363 16.777 11.293 16.707Q11.223 16.637 11.169 16.556Q11.114 16.474 11.076 16.383Q11.038 16.292 11.019 16.195Q11 16.098 11 16L11 14L9 14Q8.902 14 8.805 13.981Q8.708 13.962 8.617 13.924Q8.526 13.886 8.444 13.831Q8.363 13.777 8.293 13.707Q8.223 13.637 8.169 13.556Q8.114 13.474 8.076 13.383Q8.038 13.292 8.019 13.195Q8 13.098 8 13Q8 12.902 8.019 12.805Q8.038 12.708 8.076 12.617Q8.114 12.526 8.169 12.444Q8.223 12.363 8.293 12.293Q8.363 12.223 8.444 12.169Q8.526 12.114 8.617 12.076Q8.708 12.038 8.805 12.019Q8.902 12 9 12L11 12L11 10Q11 9.902 11.019 9.805Q11.038 9.708 11.076 9.617Q11.114 9.526 11.169 9.444Q11.223 9.363 11.293 9.293Q11.363 9.223 11.444 9.169Q11.526 9.114 11.617 9.076Q11.708 9.038 11.805 9.019Q11.902 9 12 9Q12.098 9 12.195 9.019Q12.292 9.038 12.383 9.076Q12.474 9.114 12.556 9.169Q12.637 9.223 12.707 9.293Q12.777 9.363 12.831 9.444Q12.886 9.526 12.924 9.617Q12.962 9.708 12.981 9.805Q13 9.902 13 10Z" };
/** What the taller folder's extra unit would do to folder-open: the front flap a unit lower. Not shipped. */
const TALL_FOLDER_OPEN: Drawn = { name: "folder-open (taller)", o: "M6 15l1.5 -2.9A2 2 0 0 1 9.24 11H20a2 2 0 0 1 1.94 2.5l-1.54 6a2 2 0 0 1 -1.95 1.5H4a2 2 0 0 1 -2 -2V5a2 2 0 0 1 2 -2h3.9a2 2 0 0 1 1.69 0.9l0.81 1.2a2 2 0 0 0 1.67 0.9H18a2 2 0 0 1 2 2v3" };

const FOLDERS: { title: string; stock: Drawn; tall: Drawn; note: string }[] = [
  { title: "Folder (shipped)", stock: LUCIDE_FOLDER, tall: folder, note: "Lucide's folder (y 3 to 20) beside ours after the reference app's taller folder (3 to 21): 20 by 18 on its center lines instead of 20 by 17, the tab unchanged." },
  { title: "Folder-plus (shipped)", stock: LUCIDE_FOLDER_PLUS, tall: folderPlus, note: "The toolbar's new folder, on the taller folder: its bottom on 21, beside the folder and share, and the plus half a unit lower (13.5), centered in the taller body. In the Files toolbar, New Folder and Share end on the same pixel row." },
  { title: "Folder-open (not changed)", stock: folderOpen, tall: TALL_FOLDER_OPEN, note: "Used in the icon twins entry. The same change would move its front flap down a unit. The taller preview has no filled twin: its filled strip shows the outline." },
];

/** The share candidates. Ours (C) ships; the others stay here for the owner. */
const SHARES: { title: string; icon: Drawn; note: string }[] = [
  { title: "C (shipped): 14 wide, 13 tall", icon: share, note: "The box 5 to 19 and 8 to 21 on its center lines, close to square, its bottom on the folder's; the arrow from 2 to 13." },
  { title: "A: 16 wide, 13 tall", icon: { name: "share A", o: "M12 2v11 M9 5l3 -3l3 3 M8 8H6a2 2 0 0 0 -2 2v9a2 2 0 0 0 2 2h12a2 2 0 0 0 2 -2v-9a2 2 0 0 0 -2 -2h-2", f: "M8.293 4.293L11.293 1.293L11.293 1.293Q11.434 1.152 11.617 1.076Q11.801 1 12 1Q12.199 1 12.383 1.076Q12.566 1.152 12.707 1.293L12.707 1.293L15.707 4.293Q15.777 4.363 15.831 4.444Q15.886 4.526 15.924 4.617Q15.962 4.708 15.981 4.805Q16 4.902 16 5Q16 5.098 15.981 5.195Q15.962 5.292 15.924 5.383Q15.886 5.474 15.831 5.556Q15.777 5.637 15.707 5.707Q15.637 5.777 15.556 5.831Q15.474 5.886 15.383 5.924Q15.292 5.962 15.195 5.981Q15.098 6 15 6Q14.902 6 14.805 5.981Q14.708 5.962 14.617 5.924Q14.526 5.886 14.444 5.831Q14.363 5.777 14.293 5.707L13 4.414L13 13Q13 13.098 12.981 13.195Q12.962 13.292 12.924 13.383Q12.886 13.474 12.831 13.556Q12.777 13.637 12.707 13.707Q12.637 13.777 12.556 13.831Q12.474 13.886 12.383 13.924Q12.292 13.962 12.195 13.981Q12.098 14 12 14Q11.902 14 11.805 13.981Q11.708 13.962 11.617 13.924Q11.526 13.886 11.444 13.831Q11.363 13.777 11.293 13.707Q11.223 13.637 11.169 13.556Q11.114 13.474 11.076 13.383Q11.038 13.292 11.019 13.195Q11 13.098 11 13L11 4.414L9.707 5.707Q9.637 5.777 9.556 5.831Q9.474 5.886 9.383 5.924Q9.292 5.962 9.195 5.981Q9.098 6 9 6Q8.902 6 8.805 5.981Q8.708 5.962 8.617 5.924Q8.526 5.886 8.444 5.831Q8.363 5.777 8.293 5.707Q8.223 5.637 8.169 5.556Q8.114 5.474 8.076 5.383Q8.038 5.292 8.019 5.195Q8 5.098 8 5Q8 4.902 8.019 4.805Q8.038 4.708 8.076 4.617Q8.114 4.526 8.169 4.444Q8.223 4.363 8.293 4.293ZM9 7L6 7Q3 7 3 10L3 19Q3 22 6 22L18 22Q21 22 21 19L21 10Q21 7 18 7L15 7L15 13Q15 13.147 14.986 13.294Q14.971 13.441 14.942 13.585Q14.914 13.73 14.871 13.871Q14.828 14.012 14.772 14.148Q14.715 14.284 14.646 14.414Q14.576 14.544 14.494 14.667Q14.413 14.789 14.319 14.903Q14.226 15.017 14.121 15.121Q14.017 15.226 13.903 15.319Q13.789 15.413 13.667 15.494Q13.544 15.576 13.414 15.646Q13.284 15.715 13.148 15.772Q13.012 15.828 12.871 15.871Q12.73 15.914 12.585 15.942Q12.441 15.971 12.294 15.986Q12.147 16 12 16Q11.853 16 11.706 15.986Q11.559 15.971 11.415 15.942Q11.27 15.914 11.129 15.871Q10.988 15.828 10.852 15.772Q10.716 15.715 10.586 15.646Q10.456 15.576 10.333 15.494Q10.211 15.413 10.097 15.319Q9.983 15.226 9.879 15.121Q9.774 15.017 9.681 14.903Q9.587 14.789 9.506 14.667Q9.424 14.544 9.354 14.414Q9.285 14.284 9.228 14.148Q9.172 14.012 9.129 13.871Q9.086 13.73 9.058 13.585Q9.029 13.441 9.014 13.294Q9 13.147 9 13L9 7Z" }, note: "Taller only: today's box one unit deeper and two narrower, still a little wider than tall." },
  { title: "B: 16 wide, 14 tall", icon: { name: "share B", o: "M12 1v11 M9 4l3 -3l3 3 M8 7H6a2 2 0 0 0 -2 2v10a2 2 0 0 0 2 2h12a2 2 0 0 0 2 -2v-10a2 2 0 0 0 -2 -2h-2", f: "M8.293 3.293L11.293 0.293L11.293 0.293Q11.434 0.152 11.617 0.076Q11.801 0 12 0Q12.199 0 12.383 0.076Q12.566 0.152 12.707 0.293L12.707 0.293L15.707 3.293Q15.777 3.363 15.831 3.444Q15.886 3.526 15.924 3.617Q15.962 3.708 15.981 3.805Q16 3.902 16 4Q16 4.098 15.981 4.195Q15.962 4.292 15.924 4.383Q15.886 4.474 15.831 4.556Q15.777 4.637 15.707 4.707Q15.637 4.777 15.556 4.831Q15.474 4.886 15.383 4.924Q15.292 4.962 15.195 4.981Q15.098 5 15 5Q14.902 5 14.805 4.981Q14.708 4.962 14.617 4.924Q14.526 4.886 14.444 4.831Q14.363 4.777 14.293 4.707L13 3.414L13 12Q13 12.098 12.981 12.195Q12.962 12.292 12.924 12.383Q12.886 12.474 12.831 12.556Q12.777 12.637 12.707 12.707Q12.637 12.777 12.556 12.831Q12.474 12.886 12.383 12.924Q12.292 12.962 12.195 12.981Q12.098 13 12 13Q11.902 13 11.805 12.981Q11.708 12.962 11.617 12.924Q11.526 12.886 11.444 12.831Q11.363 12.777 11.293 12.707Q11.223 12.637 11.169 12.556Q11.114 12.474 11.076 12.383Q11.038 12.292 11.019 12.195Q11 12.098 11 12L11 3.414L9.707 4.707Q9.637 4.777 9.556 4.831Q9.474 4.886 9.383 4.924Q9.292 4.962 9.195 4.981Q9.098 5 9 5Q8.902 5 8.805 4.981Q8.708 4.962 8.617 4.924Q8.526 4.886 8.444 4.831Q8.363 4.777 8.293 4.707Q8.223 4.637 8.169 4.556Q8.114 4.474 8.076 4.383Q8.038 4.292 8.019 4.195Q8 4.098 8 4Q8 3.902 8.019 3.805Q8.038 3.708 8.076 3.617Q8.114 3.526 8.169 3.444Q8.223 3.363 8.293 3.293ZM9 6L6 6Q3 6 3 9L3 19Q3 22 6 22L18 22Q21 22 21 19L21 9Q21 6 18 6L15 6L15 12Q15 12.147 14.986 12.294Q14.971 12.441 14.942 12.585Q14.914 12.73 14.871 12.871Q14.828 13.012 14.772 13.148Q14.715 13.284 14.646 13.414Q14.576 13.544 14.494 13.667Q14.413 13.789 14.319 13.903Q14.226 14.017 14.121 14.121Q14.017 14.226 13.903 14.319Q13.789 14.413 13.667 14.494Q13.544 14.576 13.414 14.646Q13.284 14.715 13.148 14.772Q13.012 14.828 12.871 14.871Q12.73 14.914 12.585 14.942Q12.441 14.971 12.294 14.986Q12.147 15 12 15Q11.853 15 11.706 14.986Q11.559 14.971 11.415 14.942Q11.27 14.914 11.129 14.871Q10.988 14.828 10.852 14.772Q10.716 14.715 10.586 14.646Q10.456 14.576 10.333 14.494Q10.211 14.413 10.097 14.319Q9.983 14.226 9.879 14.121Q9.774 14.017 9.681 13.903Q9.587 13.789 9.506 13.667Q9.424 13.544 9.354 13.414Q9.285 13.284 9.228 13.148Q9.172 13.012 9.129 12.871Q9.086 12.73 9.058 12.585Q9.029 12.441 9.014 12.294Q9 12.147 9 12L9 6Z" }, note: "Taller still: the box near square, the arrow's tip at 1, close to the grid's top." },
  { title: "D: 14 wide, 12 tall", icon: { name: "share D", o: "M12 2v12 M9 5l3 -3l3 3 M8 9H7a2 2 0 0 0 -2 2v8a2 2 0 0 0 2 2h10a2 2 0 0 0 2 -2v-8a2 2 0 0 0 -2 -2h-1", f: "M8.293 4.293L11.293 1.293L11.293 1.293Q11.434 1.152 11.617 1.076Q11.801 1 12 1Q12.199 1 12.383 1.076Q12.566 1.152 12.707 1.293L12.707 1.293L15.707 4.293Q15.777 4.363 15.831 4.444Q15.886 4.526 15.924 4.617Q15.962 4.708 15.981 4.805Q16 4.902 16 5Q16 5.098 15.981 5.195Q15.962 5.292 15.924 5.383Q15.886 5.474 15.831 5.556Q15.777 5.637 15.707 5.707Q15.637 5.777 15.556 5.831Q15.474 5.886 15.383 5.924Q15.292 5.962 15.195 5.981Q15.098 6 15 6Q14.902 6 14.805 5.981Q14.708 5.962 14.617 5.924Q14.526 5.886 14.444 5.831Q14.363 5.777 14.293 5.707L13 4.414L13 14Q13 14.098 12.981 14.195Q12.962 14.292 12.924 14.383Q12.886 14.474 12.831 14.556Q12.777 14.637 12.707 14.707Q12.637 14.777 12.556 14.831Q12.474 14.886 12.383 14.924Q12.292 14.962 12.195 14.981Q12.098 15 12 15Q11.902 15 11.805 14.981Q11.708 14.962 11.617 14.924Q11.526 14.886 11.444 14.831Q11.363 14.777 11.293 14.707Q11.223 14.637 11.169 14.556Q11.114 14.474 11.076 14.383Q11.038 14.292 11.019 14.195Q11 14.098 11 14L11 4.414L9.707 5.707Q9.637 5.777 9.556 5.831Q9.474 5.886 9.383 5.924Q9.292 5.962 9.195 5.981Q9.098 6 9 6Q8.902 6 8.805 5.981Q8.708 5.962 8.617 5.924Q8.526 5.886 8.444 5.831Q8.363 5.777 8.293 5.707Q8.223 5.637 8.169 5.556Q8.114 5.474 8.076 5.383Q8.038 5.292 8.019 5.195Q8 5.098 8 5Q8 4.902 8.019 4.805Q8.038 4.708 8.076 4.617Q8.114 4.526 8.169 4.444Q8.223 4.363 8.293 4.293ZM7 8Q4 8 4 11L4 19Q4 22 7 22L17 22Q20 22 20 19L20 11Q20 8 17 8L15 8L15 14Q15 14.147 14.986 14.294Q14.971 14.441 14.942 14.585Q14.914 14.73 14.871 14.871Q14.828 15.012 14.772 15.148Q14.715 15.284 14.646 15.414Q14.576 15.544 14.494 15.667Q14.413 15.789 14.319 15.903Q14.226 16.017 14.121 16.121Q14.017 16.226 13.903 16.319Q13.789 16.413 13.667 16.494Q13.544 16.576 13.414 16.646Q13.284 16.715 13.148 16.772Q13.012 16.828 12.871 16.871Q12.73 16.914 12.585 16.942Q12.441 16.971 12.294 16.986Q12.147 17 12 17Q11.853 17 11.706 16.986Q11.559 16.971 11.415 16.942Q11.27 16.914 11.129 16.871Q10.988 16.828 10.852 16.772Q10.716 16.715 10.586 16.646Q10.456 16.576 10.333 16.494Q10.211 16.413 10.097 16.319Q9.983 16.226 9.879 16.121Q9.774 16.017 9.681 15.903Q9.587 15.789 9.506 15.667Q9.424 15.544 9.354 15.414Q9.285 15.284 9.228 15.148Q9.172 15.012 9.129 14.871Q9.086 14.73 9.058 14.585Q9.029 14.441 9.014 14.294Q9 14.147 9 14L9 8L7 8Z" }, note: "Narrower only: today's height (12 on its center lines), 14 wide instead of 18." },
  { title: "Before: 18 wide, 12 tall", icon: { name: "share (T139)", o: "M12 2v11 M9 5l3 -3l3 3 M8 8H5a2 2 0 0 0 -2 2v8a2 2 0 0 0 2 2h14a2 2 0 0 0 2 -2v-8a2 2 0 0 0 -2 -2h-3", f: "M8.293 4.293L11.293 1.293L11.293 1.293Q11.434 1.152 11.617 1.076Q11.801 1 12 1Q12.199 1 12.383 1.076Q12.566 1.152 12.707 1.293L12.707 1.293L15.707 4.293Q15.777 4.363 15.831 4.444Q15.886 4.526 15.924 4.617Q15.962 4.708 15.981 4.805Q16 4.902 16 5Q16 5.098 15.981 5.195Q15.962 5.292 15.924 5.383Q15.886 5.474 15.831 5.556Q15.777 5.637 15.707 5.707Q15.637 5.777 15.556 5.831Q15.474 5.886 15.383 5.924Q15.292 5.962 15.195 5.981Q15.098 6 15 6Q14.902 6 14.805 5.981Q14.708 5.962 14.617 5.924Q14.526 5.886 14.444 5.831Q14.363 5.777 14.293 5.707L13 4.414L13 13Q13 13.098 12.981 13.195Q12.962 13.292 12.924 13.383Q12.886 13.474 12.831 13.556Q12.777 13.637 12.707 13.707Q12.637 13.777 12.556 13.831Q12.474 13.886 12.383 13.924Q12.292 13.962 12.195 13.981Q12.098 14 12 14Q11.902 14 11.805 13.981Q11.708 13.962 11.617 13.924Q11.526 13.886 11.444 13.831Q11.363 13.777 11.293 13.707Q11.223 13.637 11.169 13.556Q11.114 13.474 11.076 13.383Q11.038 13.292 11.019 13.195Q11 13.098 11 13L11 4.414L9.707 5.707Q9.637 5.777 9.556 5.831Q9.474 5.886 9.383 5.924Q9.292 5.962 9.195 5.981Q9.098 6 9 6Q8.902 6 8.805 5.981Q8.708 5.962 8.617 5.924Q8.526 5.886 8.444 5.831Q8.363 5.777 8.293 5.707Q8.223 5.637 8.169 5.556Q8.114 5.474 8.076 5.383Q8.038 5.292 8.019 5.195Q8 5.098 8 5Q8 4.902 8.019 4.805Q8.038 4.708 8.076 4.617Q8.114 4.526 8.169 4.444Q8.223 4.363 8.293 4.293ZM9 7L5 7Q2 7 2 10L2 18Q2 21 5 21L19 21Q22 21 22 18L22 10Q22 7 19 7L15 7L15 13Q15 13.147 14.986 13.294Q14.971 13.441 14.942 13.585Q14.914 13.73 14.871 13.871Q14.828 14.012 14.772 14.148Q14.715 14.284 14.646 14.414Q14.576 14.544 14.494 14.667Q14.413 14.789 14.319 14.903Q14.226 15.017 14.121 15.121Q14.017 15.226 13.903 15.319Q13.789 15.413 13.667 15.494Q13.544 15.576 13.414 15.646Q13.284 15.715 13.148 15.772Q13.012 15.828 12.871 15.871Q12.73 15.914 12.585 15.942Q12.441 15.971 12.294 15.986Q12.147 16 12 16Q11.853 16 11.706 15.986Q11.559 15.971 11.415 15.942Q11.27 15.914 11.129 15.871Q10.988 15.828 10.852 15.772Q10.716 15.715 10.586 15.646Q10.456 15.576 10.333 15.494Q10.211 15.413 10.097 15.319Q9.983 15.226 9.879 15.121Q9.774 15.017 9.681 14.903Q9.587 14.789 9.506 14.667Q9.424 14.544 9.354 14.414Q9.285 14.284 9.228 14.148Q9.172 14.012 9.129 13.871Q9.086 13.73 9.058 13.585Q9.029 13.441 9.014 13.294Q9 13.147 9 13L9 7Z" }, note: "The share shipped until T179, its bottom on 20: a unit above the taller folder's." },
];

const SIZES = [14, 16, 20];

//
// Props.
//

interface FolderAndShareIconsStripProps {
  readonly icons: readonly Drawn[];
  readonly size: number;
  readonly isBare?: boolean;
  readonly isFilled?: boolean;
}

//
// Style.
//

const Layout = tiwi(Column)`
  gap-8
  p-6
`;

const Section = tiwi(Column)`
  gap-2
`;

const Sizes = tiwi(Row)`
  items-start
  gap-6
`;

const Strip = tiwi(Column)`
  items-start
  gap-1
`;

const Buttons = tiwi(Row)`
  items-center
  relative
  gap-1
`;

const Heading = tiwi.text`
  text-base
  text-primary
`;

const Title = tiwi.text`
  text-sm
  text-primary
`;

const Note = tiwi.text`
  w-[760px]
  text-xs
  text-secondary
  whitespace-normal
`;

const Caption = tiwi.text`
  text-xs
  text-secondary
`;

/** A toolbar icon button's look (IconButton: the standard fill and primary ink, or bare), at any icon size. */
const Cell = tiwi(Row)`
  items-center
  justify-center
  shrink-0
  corner-continuous
  text-primary

  ${{
    fill: {
      yes: `bg-fill-2`,
      bare: ``,
    },
  }}
`;

const Guide = tiwi.view`
  h-px
  opacity-60

  ${{
    tone: {
      edge: `bg-danger`,
      body: `bg-accent`,
    },
  }}
`;

//
// Component.
//

export const FolderAndShareIconsStrip: FC<FolderAndShareIconsStripProps> = props => {
  const { icons, size, isBare, isFilled } = props;
  const side = size + 12;
  const at = (y: number) => (side - size) / 2 + (y / 24) * size;

  return (
    <Strip>
      <Buttons>
        {icons.map((icon, k) => (
          <Cell key={k} $fill={isBare ? "bare" : "yes"} style={{ w: side, h: side, radius: 10 }}>
            {isFilled && icon.f ? <Icon icon={icon as IconData & { f: string }} isFilled size={size} /> : <Icon icon={icon} size={size} stroke={1.75} />}
          </Cell>
        ))}
        <Guide $tone="edge" style={{ abs: [-4, at(2) - 0.5, -4, undefined] }} />
        <Guide $tone="body" style={{ abs: [-4, at(5) - 0.5, -4, undefined] }} />
        <Guide $tone="edge" style={{ abs: [-4, at(22), -4, undefined] }} />
      </Buttons>
      <Caption>{`${size} pt${isBare ? ", bare" : ""}${isFilled ? ", filled" : ""}`}</Caption>
    </Strip>
  );
};

export const FolderAndShareIcons: FC = () => (
  <Layout>
    <Note>For the owner to choose (T179). The folder and the new folder after the reference app's taller folder, beside Lucide's; the share candidates, each in a toolbar with the icons it sits beside. The thin lines are the taller folder's ink top and bottom and its body's top. Switch between light and dark with the canvas's appearance.</Note>
    <Heading>Folders</Heading>
    {FOLDERS.map(row => (
      <Section key={row.title}>
        <Title>{row.title}</Title>
        <Sizes>
          {SIZES.map(size => <FolderAndShareIconsStrip key={size} icons={[row.stock, row.tall]} size={size} />)}
          {SIZES.map(size => <FolderAndShareIconsStrip key={size} icons={[row.stock, row.tall]} size={size} isFilled />)}
        </Sizes>
        <Note>{row.note}</Note>
      </Section>
    ))}
    <Heading>Share, in a toolbar</Heading>
    {SHARES.map(row => (
      <Section key={row.title}>
        <Title>{row.title}</Title>
        <Sizes>
          {SIZES.map(size => <FolderAndShareIconsStrip key={size} icons={[panelLeft, chevronLeft, chevronRight, folder, folderPlus, row.icon, search]} size={size} />)}
        </Sizes>
        <Sizes>
          {SIZES.map(size => <FolderAndShareIconsStrip key={size} icons={[panelLeft, chevronLeft, chevronRight, folder, folderPlus, row.icon, search]} size={size} isBare />)}
        </Sizes>
        <Sizes>
          {SIZES.map(size => <FolderAndShareIconsStrip key={size} icons={[folder, folderPlus, row.icon, search]} size={size} isFilled />)}
        </Sizes>
        <Note>{row.note}</Note>
      </Section>
    ))}
  </Layout>
);

export const FolderAndShareIconsCompare = entry("Icons: folder and share (compare)", () => <FolderAndShareIcons />,
  { group: "Foundations/Icons", size: "content" });
