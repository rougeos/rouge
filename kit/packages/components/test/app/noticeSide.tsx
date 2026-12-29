// Where a notice's words stand (test/card_side.py; T1889): the desktop's own card, as a banner and
// as a row of the column, with words in Latin, Hebrew and Arabic.
//   ns-ID          a card (CARDS), ns-col-ID the same in the column.
import type { FC } from "react";
import { render } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { NoticeCard } from "../../../../../desktop/apps/shell-notices/src/noticeCard.tsx";

//
// Constants.
//

const SHORT = "פגישה בשעה 12:30.";
const CARDS = [
  { id: "latin", title: "Lunch", body: "See you at 12:30." },
  { id: "short", title: "ארוחת צהריים", body: SHORT },
  { id: "long", title: "סקר החוף הצפוני לשנת אלפיים ועשרים ושש, גרסה ראשונה להערות", body: "המסמך מוכן לקריאה. אם יש הערות, כתבו אותן עד יום חמישי, ואז נשלח את הגרסה הסופית לכל המשתתפים בפגישה." },
  { id: "cut", title: "סקר החוף הצפוני לשנת אלפיים ועשרים ושש, גרסה ראשונה להערות, ועוד נספח ארוך מאוד על מפלס הים ועל החולות הנודדים", body: "המסמך מוכן לקריאה. אם יש הערות, כתבו אותן עד יום חמישי, ואז נשלח את הגרסה הסופית לכל המשתתפים בפגישה, יחד עם המפות והתמונות מן הסקר האחרון." },
  { id: "arabic", title: "تقرير سنوي", body: "الاجتماع غدا في الساعة 10:00 صباحا. الرجاء قراءة المستند قبل ذلك وإرسال الملاحظات." },
  { id: "mixed", title: "Mia", body: SHORT },
  { id: "lines", title: "רשימה", body: "חלב ולחם.\nביצים." },
] as const;

//
// Style.
//

const Page = tiwi.view`
  flex
  flex-row
  items-start
  gap-4
  p-4
`;

const Stack = tiwi.view`
  gap-2
`;

const Black = tiwi.view`
  gap-2
  p-2
  bg-black
  text-primary
`;

//
// Component.
//

const noop = () => undefined;

const card = (c: (typeof CARDS)[number], place: "banner" | "column", testID: string) => (
  <NoticeCard key={c.id} appName="Chat" title={c.title} body={c.body} time="now" tile={null} actions={[]} place={place} controls="hover"
    isAnnounced={false} isCritical={false} isUnread={false} testID={testID} onClose={noop} onAction={noop} />
);

const App: FC = () => (
  <Page>
    <Stack role="none">{CARDS.map(c => card(c, "banner", `ns-${c.id}`))}</Stack>
    <Black role="none" appearance="dark">{CARDS.map(c => card(c, "column", `ns-col-${c.id}`))}</Black>
  </Page>
);

render(<App />);
