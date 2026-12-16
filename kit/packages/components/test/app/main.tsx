// The controls under test (test/behaviour.py): each control with a readout of what it did, so the
// test drives them with real pointer and keyboard input and reads the result through the inspect
// interface.
import { useState } from "react";
import { render } from "@rouge-kit/react";
import { search } from "@rouge-kit/icons";
import { Button, IconButton, Switch, Checkbox, RadioGroup, SegmentedControl, TextInput, TextArea, WindowFrame } from "../../src/index.ts";

function Out({ id, v }: { id: string; v: unknown }) {
  return <text testID={id} role="status" aria-label={`${id}=${String(v)}`} className="text-xs">{`${id}=${String(v)}`}</text>;
}

function App() {
  const [presses, setPresses] = useState(0);
  const [defaults, setDefaults] = useState(0);
  const [disabled, setDisabled] = useState(0);
  const [icon, setIcon] = useState(0);
  const [sw, setSw] = useState(false);
  const [cb, setCb] = useState(false);
  const [radio, setRadio] = useState("a");
  const [seg, setSeg] = useState("one");
  const [text, setText] = useState("");
  const [submitted, setSubmitted] = useState("");
  const [cancelled, setCancelled] = useState(0);
  const [area, setArea] = useState("");
  const [cancels, setCancels] = useState(0);
  const [closes, setCloses] = useState(0);
  const [search2, setSearch2] = useState("");
  return (
    <view className="flex flex-col gap-3 p-6 bg-surface-1 w-full h-full">
      <WindowFrame testID="win" title="Window" width={300} height={52} onClose={() => setCloses((n) => n + 1)} />
      <view className="flex flex-row gap-2 items-center">
        <Button testID="btn" onPress={() => setPresses((n) => n + 1)}>Press Me</Button>
        <Button testID="btn-default" variant="primary" isDefault onPress={() => setDefaults((n) => n + 1)}>Default</Button>
        <Button testID="btn-disabled" disabled onPress={() => setDisabled((n) => n + 1)}>Disabled</Button>
        <IconButton testID="icon-btn" icon={search} label="Search" onPress={() => setIcon((n) => n + 1)} />
        <Button testID="btn-cancel" variant="light" isCancel onPress={() => setCancels((n) => n + 1)}>Cancel</Button>
      </view>
      <view className="flex flex-row gap-4 items-center">
        <Switch testID="switch" label="Wi-Fi" checked={sw} onChange={setSw} />
        <Checkbox testID="checkbox" checked={cb} onChange={setCb}>Remember Me</Checkbox>
        <Checkbox testID="mixed" mixed>Some</Checkbox>
      </view>
      <RadioGroup testID="radios" label="Size" value={radio} onChange={setRadio} options={[{ value: "a", label: "Small" }, { value: "b", label: "Medium" }, { value: "c", label: "Large" }]} />
      <SegmentedControl testID="segments" label="View" value={seg} onChange={setSeg} options={[{ value: "one", label: "One" }, { value: "two", label: "Two" }, { value: "three", label: "Three" }]} />
      <view className="w-64"><TextInput testID="field" label="Name" placeholder="Name" value={text} onChange={setText} onSubmit={setSubmitted} onCancel={() => setCancelled((n) => n + 1)} /></view>
      <view className="w-64"><TextInput testID="search" label="Search" clearable value={search2} onChange={setSearch2} /></view>
      <view className="w-64"><TextArea testID="area" label="Notes" value={area} onChange={setArea} /></view>
      <view className="flex flex-col">
        <Out id="out-presses" v={presses} />
        <Out id="out-defaults" v={defaults} />
        <Out id="out-disabled" v={disabled} />
        <Out id="out-icon" v={icon} />
        <Out id="out-switch" v={sw} />
        <Out id="out-checkbox" v={cb} />
        <Out id="out-radio" v={radio} />
        <Out id="out-seg" v={seg} />
        <Out id="out-text" v={text} />
        <Out id="out-submitted" v={submitted} />
        <Out id="out-cancelled" v={cancelled} />
        <Out id="out-area" v={area.length} />
        <Out id="out-cancels" v={cancels} />
        <Out id="out-closes" v={closes} />
        <Out id="out-search" v={search2} />
      </view>
    </view>
  );
}

render(<App />);
