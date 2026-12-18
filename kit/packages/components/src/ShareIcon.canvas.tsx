// Our share icon (T132) against Lucide's and two alternates, in a toolbar: each between folder-plus
// and search, at 14, 16, 18 and 20 px, outline and, where it has one, filled. The thin lines are
// the folder's ink top and bottom (y 2 and 21 on the 24 grid), so its alignment can be read.
// Lucide's share and the alternates are inline here; the icon set ships only ours.
import { entry } from "@rouge-kit/canvas";
import { tiwi } from "@rouge-kit/style";
import { folderPlus, search, share, type Icon as IconData } from "@rouge-kit/icons";
import { Icon } from "./Icon.tsx";
import { Column, Row } from "./layout.tsx";
import { Preview } from "./preview.tsx";

const Title = tiwi.text`text-sm text-primary`;
const Note = tiwi.text`text-xs text-tertiary whitespace-normal w-[720px]`;
const SizeLabel = tiwi.text`text-xs text-secondary`;
/** A toolbar icon button's look (Button.tsx, IconButton: the standard fill, secondary ink), at any icon size. */
const Cell = tiwi.view`flex flex-row items-center justify-center shrink-0 corner-continuous bg-fill-2 text-secondary`;
const Guide = tiwi.view`bg-danger/60`;

/** Lucide 1.92.0's share and the twin we drew for it (2026-12-16), as they were before T132. */
const LUCIDE: IconData & { f: string } = {
  name: "share (Lucide)",
  o: "M12 2v13 M16 6l-4 -4l-4 4 M4 12v8a2 2 0 0 0 2 2h12a2 2 0 0 0 2 -2v-8",
  f: "M15.293 6.707L13 4.414L13 15Q13 15.098 12.981 15.195Q12.962 15.292 12.924 15.383Q12.886 15.474 12.831 15.556Q12.777 15.637 12.707 15.707Q12.637 15.777 12.556 15.831Q12.474 15.886 12.383 15.924Q12.292 15.962 12.195 15.981Q12.098 16 12 16Q11.902 16 11.805 15.981Q11.708 15.962 11.617 15.924Q11.526 15.886 11.444 15.831Q11.363 15.777 11.293 15.707Q11.223 15.637 11.169 15.556Q11.114 15.474 11.076 15.383Q11.038 15.292 11.019 15.195Q11 15.098 11 15L11 4.414L8.707 6.707Q8.637 6.777 8.556 6.831Q8.474 6.886 8.383 6.924Q8.292 6.962 8.195 6.981Q8.098 7 8 7Q7.902 7 7.805 6.981Q7.708 6.962 7.617 6.924Q7.526 6.886 7.444 6.831Q7.363 6.777 7.293 6.707Q7.223 6.637 7.169 6.556Q7.114 6.474 7.076 6.383Q7.038 6.292 7.019 6.195Q7 6.098 7 6Q7 5.902 7.019 5.805Q7.038 5.708 7.076 5.617Q7.114 5.526 7.169 5.444Q7.223 5.363 7.293 5.293L11.293 1.293L11.293 1.293Q11.434 1.152 11.617 1.076Q11.801 1 12 1Q12.199 1 12.383 1.076Q12.566 1.152 12.707 1.293L12.707 1.293L16.707 5.293Q16.848 5.434 16.924 5.617Q17 5.801 17 6Q17 6.199 16.924 6.383Q16.848 6.566 16.707 6.707Q16.637 6.777 16.556 6.831Q16.474 6.886 16.383 6.924Q16.292 6.962 16.195 6.981Q16.098 7 16 7Q15.902 7 15.805 6.981Q15.708 6.962 15.617 6.924Q15.526 6.886 15.444 6.831Q15.363 6.777 15.293 6.707ZM9 11L4 11Q3.902 11 3.805 11.019Q3.708 11.038 3.617 11.076Q3.526 11.114 3.444 11.169Q3.363 11.223 3.293 11.293Q3.223 11.363 3.169 11.444Q3.114 11.526 3.076 11.617Q3.038 11.708 3.019 11.805Q3 11.902 3 12L3 20Q3 20.147 3.014 20.294Q3.029 20.441 3.058 20.585Q3.086 20.73 3.129 20.871Q3.172 21.012 3.228 21.148Q3.285 21.284 3.354 21.414Q3.424 21.544 3.506 21.667Q3.587 21.789 3.681 21.903Q3.774 22.017 3.879 22.121Q3.983 22.226 4.097 22.319Q4.211 22.413 4.333 22.494Q4.456 22.576 4.586 22.646Q4.716 22.715 4.852 22.772Q4.988 22.828 5.129 22.871Q5.27 22.914 5.415 22.942Q5.559 22.971 5.706 22.986Q5.853 23 6 23L18 23Q18.147 23 18.294 22.986Q18.441 22.971 18.585 22.942Q18.73 22.914 18.871 22.871Q19.012 22.828 19.148 22.772Q19.284 22.715 19.414 22.646Q19.544 22.576 19.667 22.494Q19.789 22.413 19.903 22.319Q20.017 22.226 20.121 22.121Q20.226 22.017 20.319 21.903Q20.413 21.789 20.494 21.667Q20.576 21.544 20.646 21.414Q20.715 21.284 20.772 21.148Q20.828 21.012 20.871 20.871Q20.914 20.73 20.942 20.585Q20.971 20.441 20.986 20.294Q21 20.147 21 20L21 12Q21 11.902 20.981 11.805Q20.962 11.708 20.924 11.617Q20.886 11.526 20.831 11.444Q20.777 11.363 20.707 11.293Q20.637 11.223 20.556 11.169Q20.474 11.114 20.383 11.076Q20.292 11.038 20.195 11.019Q20.098 11 20 11L15 11L15 15Q15 15.147 14.986 15.294Q14.971 15.441 14.942 15.585Q14.914 15.73 14.871 15.871Q14.828 16.012 14.772 16.148Q14.715 16.284 14.646 16.414Q14.576 16.544 14.494 16.667Q14.413 16.789 14.319 16.903Q14.226 17.017 14.121 17.121Q14.017 17.226 13.903 17.319Q13.789 17.413 13.667 17.494Q13.544 17.576 13.414 17.646Q13.284 17.715 13.148 17.772Q13.012 17.828 12.871 17.871Q12.73 17.914 12.585 17.942Q12.441 17.971 12.294 17.986Q12.147 18 12 18Q11.853 18 11.706 17.986Q11.559 17.971 11.415 17.942Q11.27 17.914 11.129 17.871Q10.988 17.828 10.852 17.772Q10.716 17.715 10.586 17.646Q10.456 17.576 10.333 17.494Q10.211 17.413 10.097 17.319Q9.983 17.226 9.879 17.121Q9.774 17.017 9.681 16.903Q9.587 16.789 9.506 16.667Q9.424 16.544 9.354 16.414Q9.285 16.284 9.228 16.148Q9.172 16.012 9.129 15.871Q9.086 15.73 9.058 15.585Q9.029 15.441 9.014 15.294Q9 15.147 9 15L9 11Z",
};
/** Alternate C: a narrower, taller box (14 by 11) and the same small arrow. */
const C: IconData = { name: "share C", o: "M12 3v11 M9 6l3 -3l3 3 M8.5 9H7a2 2 0 0 0 -2 2v7a2 2 0 0 0 2 2h10a2 2 0 0 0 2 -2v-7a2 2 0 0 0 -2 -2h-1.5" };
/** Alternate D: a closed box; the shaft crosses its top edge. */
const D: IconData = { name: "share D", o: "M12 3v12 M9 6l3 -3l3 3 M7 10h10a2 2 0 0 1 2 2v6a2 2 0 0 1 -2 2H7a2 2 0 0 1 -2 -2v-6a2 2 0 0 1 2 -2Z" };

const SIZES = [14, 16, 18, 20] as const;
const VARIANTS: { icon: IconData; title: string; note: string }[] = [
  { icon: LUCIDE, title: "Before: Lucide's share", note: "Runs from 2 to 22 on the grid where the folder runs from 3 to 20: its tray hangs a unit below the folder's bottom line and its arrow stands a unit above, so it looks taller and narrower than its neighbors." },
  { icon: share, title: "Ours (shipped): a box open at the top, the arrow rising out of it", note: "Candidate A with the shaft ended at 14 instead of 15: on the folder's lines (3 to 20); the top edge's stubs end 2 units clear of the shaft; the twin keeps 4 units of fill under the shaft's slot." },
  { icon: C, title: "Alternate C: narrower and taller", note: "A box 14 wide and 11 tall: closer to a square, a little lighter beside the wide folder; its top edge's stubs end 1.5 units from the shaft, against 2 in ours." },
  { icon: D, title: "Alternate D: a closed box", note: "The literal closed box: at 14 and 16 px the shaft crossing the top edge makes a blot where they meet." },
];

/** Three toolbar buttons at one icon size, with the folder's top and bottom drawn across them. */
function Strip({ icon, size, filled }: { icon: IconData; size: number; filled: boolean }) {
  const side = size + 12;
  const top = (side - size) / 2;
  const icons = [folderPlus, icon, search] as IconData[];
  return (
    <Column $gap="1" $align="start">
      <view className="relative flex flex-row gap-1">
        {icons.map((i, k) => (
          <Cell key={k} style={{ w: side, h: side, radius: 10 }}>
            {filled && i.f ? <Icon icon={i as IconData & { f: string }} filled size={size} /> : <Icon icon={i} size={size} stroke={1.75} />}
          </Cell>
        ))}
        <Guide style={{ abs: [-4, top + (2 / 24) * size - 0.5, -4, null], h: 0.5 }} role="none" />
        <Guide style={{ abs: [-4, top + (21 / 24) * size, -4, null], h: 0.5 }} role="none" />
      </view>
      <SizeLabel>{`${size} px${filled ? ", filled" : ""}`}</SizeLabel>
    </Column>
  );
}

export const ShareIcon = entry("Share icon", () => (
  <Preview>
    <Column $gap="6">
      {VARIANTS.map(({ icon, title, note }) => (
        <Column key={icon.name} $gap="2">
          <Title>{title}</Title>
          <Row $gap="6" $align="start">
            {SIZES.map((s) => <Strip key={s} icon={icon} size={s} filled={false} />)}
          </Row>
          {icon.f ? (
            <Row $gap="6" $align="start">
              {SIZES.map((s) => <Strip key={s} icon={icon} size={s} filled />)}
            </Row>
          ) : null}
          <Note>{note}</Note>
        </Column>
      ))}
    </Column>
  </Preview>
), { group: "Components/Foundations", size: "content" });
