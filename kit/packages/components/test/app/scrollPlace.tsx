// Scroll views that open where the person left them (test/scroll_place.py, T549): one that scrolls
// down, a strip that scrolls sideways with one that scrolls down inside it, and one that scrolls
// both ways. The app keeps what `onScroll` tells and gives it back as `initialScroll`, when its page
// is built again ("back") and when the window opens (START_PLACES, as saved by an earlier run).
import { useRef, useState, type FC, type ReactNode, type Ref } from "react";
import { native, render, type HostNode } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { Column, Row } from "../../src/index.ts";

//
// Types.
//

type Name = "down" | "strip" | "inner" | "both";
type Place = { x: number; y: number };

//
// Constants.
//

const NAMES: readonly Name[] = ["down", "strip", "inner", "both"];
const START = JSON.parse(process.env.START_PLACES ?? "{}") as Partial<Record<Name, Place>>;

//
// Props.
//

interface AreaProps {
  readonly name: Name;
  readonly place: Place | undefined;
  readonly isSideways?: boolean;
  readonly isDown?: boolean;
  readonly ref: Ref<HostNode>;
  readonly children: ReactNode;
  readonly onScroll: (name: Name, place: Place) => void;
}

interface OutProps {
  readonly id: string;
  readonly value: string;
}

//
// Style.
//

const Layout = tiwi(Column)`
  gap-3
  p-4
  w-full
  h-full
  bg-surface-1
`;

const Button = tiwi.view`
  w-16
  h-6
  bg-gray-300
`;

const Scroller = tiwi.scroll`
  w-[280px]
  h-[160px]
`;

const Tall = tiwi.view`
  w-full
  h-[1200px]
  shrink-0
  bg-gray-200
`;

const Short = tiwi.view`
  w-full
  h-[400px]
  shrink-0
  bg-gray-200
`;

const Wide = tiwi(Row)`
  w-[900px]
  h-[140px]
  shrink-0
  pl-[300px]
  bg-gray-200
`;

const Slot = tiwi.view`
  w-[280px]
  h-[140px]
`;

const Large = tiwi.view`
  w-[900px]
  h-[900px]
  shrink-0
  bg-gray-200
`;

const Readout = tiwi.text`
  text-xs
`;

//
// Component.
//

// A scroll view given the place it is built at. What `onScroll` tells goes back as it came.
const Area: FC<AreaProps> = props => {
  const { name, place, isSideways, isDown, ref, children, onScroll } = props;
  return (
    <Scroller testID={name} ref={ref} horizontal={isSideways} vertical={isDown} initialScroll={place && { offset: place }}
      onScroll={at => onScroll(name, at)}>
      {children}
    </Scroller>
  );
};

const Out: FC<OutProps> = props => {
  const { id, value } = props;
  return <Readout testID={`out-${id}`} role="status" aria-label={`out-${id}=${value}`}>{`${id}=${value}`}</Readout>;
};

const App: FC = () => {
  const [isAway, setIsAway] = useState(false);
  const [isShort, setIsShort] = useState(false);
  const [told, setTold] = useState<readonly string[]>([]);
  const [asked, setAsked] = useState("none");
  const places = useRef<Partial<Record<Name, Place>>>({ ...START });
  const down = useRef<HostNode>(null);
  const strip = useRef<HostNode>(null);
  const inner = useRef<HostNode>(null);
  const both = useRef<HostNode>(null);
  const areas = { down, strip, inner, both };

  const keep = (name: Name, place: Place) => {
    places.current[name] = place;
    setTold(all => [...all, `${name}:${Math.round(place.x)},${Math.round(place.y)}`]);
  };
  const show = (name: Name, offset: number | Place) => native.show(areas[name].current!, { offset });
  const ask = async () => {
    const all = await Promise.all(NAMES.map(name => native.scroll(areas[name].current!)));
    setAsked(all.map((at, i) => `${NAMES[i]}:${at ? at.map(Math.round).join(",") : "none"}`).join(" "));
  };

  return (
    <Layout>
      <Row>
        <Button testID="leave" role="button" aria-label="leave" onPress={() => { setIsAway(true); setTold([]); }} />
        <Button testID="back" role="button" aria-label="back" onPress={() => setIsAway(false)} />
        <Button testID="move" role="button" aria-label="move"
          onPress={() => { show("down", 410); show("strip", 260); show("inner", 90); show("both", { x: 60, y: 90 }); }} />
        <Button testID="both-down" role="button" aria-label="both, down only" onPress={() => show("both", 200)} />
        <Button testID="inner-back" role="button" aria-label="inner, as told" onPress={() => show("inner", { x: 0, y: 40 })} />
        <Button testID="shorten" role="button" aria-label="shorten" onPress={() => setIsShort(true)} />
        <Button testID="ask" role="button" aria-label="ask" onPress={() => void ask()} />
      </Row>
      <Out id="told" value={told.join(" ") || "none"} />
      <Out id="asked" value={asked} />
      {isAway ? <Readout testID="away">Away</Readout> : (
        <>
          <Area name="down" ref={down} place={places.current.down} onScroll={keep}>
            {isShort ? <Short testID="down-content" /> : <Tall testID="down-content" />}
          </Area>
          <Area name="strip" ref={strip} place={places.current.strip} isSideways onScroll={keep}>
            <Wide testID="strip-content">
              <Slot>
                <Area name="inner" ref={inner} place={places.current.inner} onScroll={keep}><Tall testID="inner-content" /></Area>
              </Slot>
            </Wide>
          </Area>
          <Area name="both" ref={both} place={places.current.both} isSideways isDown onScroll={keep}><Large testID="both-content" /></Area>
        </>
      )}
    </Layout>
  );
};

render(<App />);
