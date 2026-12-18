// example:start
import { useState, type FC } from "react";
import { Row, Select } from "@rouge-kit/components";
import { tiwi } from "@rouge-kit/style";

//
// Constants.
//

const SIZES = [
  { value: "small", label: "Small" },
  { value: "medium", label: "Medium" },
  { value: "large", label: "Large" },
];

//
// Style.
//

const Layout = tiwi(Row)`
  items-center
  gap-2
`;

const Label = tiwi.text`
  text-xs
  text-primary
`;

//
// Component.
//

export const SizeSelect: FC = () => {
  const [size, setSize] = useState("medium");

  return (
    <Layout>
      <Label>Size</Label>
      <Select label="Size" options={SIZES} value={size} onChange={setSize} />
    </Layout>
  );
};
// example:end
