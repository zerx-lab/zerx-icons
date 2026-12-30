import { ColorPicker } from "@zerx-ui/react";
import { useState } from "react";

export default function Controlled() {
  const [value, setValue] = useState("#6B97FF");
  return (
    <div style={{ display: "flex", flexDirection: "column", alignItems: "center", gap: 12 }}>
      <ColorPicker value={value} onValueChange={setValue} />
      <p style={{ margin: 0 }}>
        Current: <code>{value}</code>
      </p>
    </div>
  );
}
