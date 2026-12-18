// example:start
import { useState, type FC } from "react";
import { SegmentedControl } from "@rouge-kit/components";
import { columns3, layoutGrid, list } from "@rouge-kit/icons";

//
// Types.
//

type Arrangement = "list" | "grid" | "columns";

//
// Component.
//

export const LayoutPicker: FC = () => {
  const [arrangement, setArrangement] = useState<Arrangement>("list");

  return (
    <SegmentedControl
      label="Layout"
      value={arrangement}
      onChange={setArrangement}
      options={[
        { value: "list", label: "List", icon: list },
        { value: "grid", label: "Grid", icon: layoutGrid },
        { value: "columns", label: "Columns", icon: columns3 },
      ]}
    />
  );
};
// example:end
