// The fixture for comparing threading models (tests/bench/threads.py, docs/lists.md "Threading
// models"): a press that changes state, presses whose handlers take 50 ms and 500 ms, a
// controlled text field, an element whose width follows the window, and a React list beside a
// template list, to see what a slow handler holds up; timers that stall the script 300 ms after
// a press (later-50, later-500), to stall it in the middle of a scroll, and a spinner the
// renderer turns (shown while `spin` is on: a window with it is never idle); and a press that
// throws from a timer (`crash`), which ends the app's thread.
import { render, TemplateList, VirtualList } from "@rouge-kit/react";
import { useState } from "react";

const ROWS = Array.from({ length: 10000 }, (_, i) => ({ id: i, name: `Row ${i}` }));
// The same rows renamed: a data change (button `data`), for the check that no list draws a
// blank row it fills in later (tests/conformance/run.py, `no-async-load`).
const RENAMED = ROWS.map((r) => ({ id: r.id, name: `Item ${r.id}` }));

function busy(ms: number) {
  const end = performance.now() + ms;
  while (performance.now() < end) {
    // A handler that takes this long, as a slow script would.
  }
}

function Button({ id, onPress }: { id: string; onPress: () => void }) {
  return (
    <view testID={id} role="button" aria-label={id} onPress={onPress} className="h-7 px-3 rounded bg-gray-200 dark:bg-gray-700 items-center justify-center">
      <text className="text-xs text-gray-900 dark:text-gray-100">{id}</text>
    </view>
  );
}

function App() {
  const [count, setCount] = useState(0);
  const [text, setText] = useState("");
  const [spin, setSpin] = useState(false);
  const [lists, setLists] = useState(true);
  const [renamed, setRenamed] = useState(false);
  const rows = renamed ? RENAMED : ROWS;
  return (
    <view className="flex flex-col gap-2 p-3 w-full h-full">
      <view className="flex flex-row gap-2 items-center">
        <Button id="press" onPress={() => setCount((c) => c + 1)} />
        <Button id="slow-50" onPress={() => { busy(50); setCount((c) => c + 1); }} />
        <Button id="slow-500" onPress={() => { busy(500); setCount((c) => c + 1); }} />
        <Button id="slow-3000" onPress={() => { busy(3000); setCount((c) => c + 1); }} />
        <Button id="later-50" onPress={() => setTimeout(() => busy(50), 300)} />
        <Button id="later-500" onPress={() => setTimeout(() => busy(500), 300)} />
        <Button id="spin" onPress={() => setSpin((s) => !s)} />
        <Button id="lists" onPress={() => setLists((l) => !l)} />
        <Button id="data" onPress={() => setRenamed((r) => !r)} />
        {/* An error nothing catches, thrown in a timer: ends the app's thread (apps/canvas/test/worker.py). */}
        <Button id="crash" onPress={() => setTimeout(() => { throw new Error("thrown from a timer, on purpose"); }, 0)} />
        {spin ? <view testID="spinner" className="size-4 rounded-sm bg-blue-500 animate-spin" /> : null}
        <text testID="count" aria-label={`Count ${count}`} className="text-xs text-gray-900 dark:text-gray-100">{`Count ${count}`}</text>
      </view>
      <input testID="field" aria-label={`Field ${text}`} value={text} onChangeText={setText} className="h-7 w-64 px-2 rounded bg-white dark:bg-gray-800 text-gray-900 dark:text-gray-100" />
      <text testID="echo" aria-label={`Echo ${text}`} className="text-xs text-gray-900 dark:text-gray-100">{`Echo ${text}`}</text>
      <view testID="bar" className="h-2 w-full bg-blue-300" />
      {lists ? <view className="flex flex-row gap-2 grow min-h-0">
        <VirtualList testID="rlist" className="h-full w-64" items={rows} rowHeight={28} getKey={(r) => r.id}
          renderRow={(r) => <view testID={`r-${r.id}`} className="h-7 px-2 justify-center"><text className="text-xs text-gray-900 dark:text-gray-100">{r.name}</text></view>} />
        <TemplateList testID="tlist" className="h-full w-64" items={rows} keyField="id" rowHeight={28}
          row={(r) => <view testID={`t-${r.id}`} className="h-7 px-2 justify-center"><text className="text-xs text-gray-900 dark:text-gray-100">{r.name}</text></view>} />
      </view> : null}
    </view>
  );
}

render(<App />);
