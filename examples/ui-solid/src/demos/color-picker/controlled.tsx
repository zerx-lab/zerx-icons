import { ColorPicker } from "@zerx-ui/solid";
import { createSignal } from "solid-js";

export default function Controlled() {
  const [value, setValue] = createSignal("#6B97FF");
  return (
    <div style={{ display: "flex", "flex-direction": "column", "align-items": "center", gap: "12px" }}>
      <ColorPicker value={value()} onValueChange={setValue} />
      <p style={{ margin: 0 }}>
        Current: <code>{value()}</code>
      </p>
    </div>
  );
}
