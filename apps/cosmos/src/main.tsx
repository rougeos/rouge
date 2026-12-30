import { render } from "@rouge-kit/react";
import { Browser } from "./browser.tsx";

render(<Browser defaultAddress={process.env.COSMOS_START_URL} testID="cosmos" />);
