import { useState } from "react";

const FRUITS = [
  "Apple", "Apricot", "Banana", "Blackberry", "Blueberry", "Cherry", "Clementine", "Coconut",
  "Date", "Dragon fruit", "Fig", "Grape", "Grapefruit", "Guava", "Kiwi", "Lemon", "Lime",
  "Lychee", "Mango", "Melon", "Nectarine", "Orange", "Papaya", "Passion fruit", "Peach",
  "Pear", "Pineapple", "Plum", "Pomegranate", "Raspberry", "Strawberry", "Watermelon",
  "تفاح (apple)", "שזיף (plum)", "苹果 (apple)", "りんご (apple)",
];

export function TextAndList() {
  const [filter, setFilter] = useState("");
  const [picked, setPicked] = useState<string | null>(null);
  const shown = FRUITS.filter((f) => f.toLowerCase().includes(filter.toLowerCase()));
  return (
    <div className="card grow">
      <h2>Text field and scrolling list</h2>
      <input
        id="fruit-filter"
        className="field"
        placeholder="Filter fruit…"
        value={filter}
        onChange={(e) => setFilter(e.target.value ?? "")}
      />
      <p className="muted">
        {shown.length} of {FRUITS.length} shown{picked ? ` · picked ${picked}` : ""}
      </p>
      <div className="scroll" id="fruit-list">
        {shown.map((f) => (
          <div key={f} id={`fruit-${FRUITS.indexOf(f)}`} role="option" className={f === picked ? "item selected" : "item"} onClick={() => setPicked(f)}>
            {f}
          </div>
        ))}
      </div>
    </div>
  );
}
