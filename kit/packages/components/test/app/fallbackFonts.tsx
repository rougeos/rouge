// Fallback fonts (test/fallback_fonts.py; T356): text in a script that none of the fonts the window
// has loaded covers, shown for the first time in a running window. The window opens on a Latin
// line; ff-hebrew adds lines in Hebrew, then ff-arabic lines in Arabic, each the first text of its
// script in the process, so each needs a fallback font the window has not loaded yet. ff-korean and
// ff-thai add lines whose font is a file of ours that is opened with the first text in it (D232).
import { useState, type FC } from "react";
import { Button, Text } from "@rouge-kit/components";
import { render } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";

//
// Constants.
//

const HEBREW = "כותרת ארוכה מדי בשביל השורה שלה";
const ARABIC = "عنوان طويل جدا بالنسبة إلى السطر";
const KOREAN = "한 줄에 다 들어가지 않는 긴 제목";
const THAI = "ชื่อเรื่องยาวเกินกว่าที่บรรทัดนี้จะแสดงได้";

//
// Style.
//

const Page = tiwi.view`
  flex
  flex-col
  gap-2
  p-4
  w-full
  h-full
  bg-surface-1
`;

const Buttons = tiwi.view`
  flex
  flex-row
  gap-2
`;

const Lines = tiwi.view`
  flex
  flex-col
  gap-1
`;

//
// Component.
//

const App: FC = () => {
  const [shown, setShown] = useState<readonly string[]>([]);
  const lines = (s: string) => [1, 2, 3].map(i => <Text key={`${s}-${i}`}>{`${s} ${i}`}</Text>);
  return (
    <Page>
      <Buttons>
        <Button testID="ff-hebrew" onPress={() => setShown(s => [...s, HEBREW])}>Hebrew</Button>
        <Button testID="ff-arabic" onPress={() => setShown(s => [...s, ARABIC])}>Arabic</Button>
        <Button testID="ff-korean" onPress={() => setShown(s => [...s, KOREAN])}>Korean</Button>
        <Button testID="ff-thai" onPress={() => setShown(s => [...s, THAI])}>Thai</Button>
      </Buttons>
      <Lines>
        <Text>A line of Latin text</Text>
        {shown.flatMap(lines)}
      </Lines>
    </Page>
  );
};

render(<App />);
