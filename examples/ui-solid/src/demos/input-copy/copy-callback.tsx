import { InputCopy } from "@zerx-ui/solid";
import { createSignal } from "solid-js";

export default function CopyCallback() {
  const [count, setCount] = createSignal(0);
  return (
    <div style={{ display: "flex", "flex-direction": "column", gap: "8px", width: "288px", "max-width": "100%" }}>
      <InputCopy
        label="Share link"
        value="https://ui.zerx.dev/components/input-copy"
        onCopy={() => setCount((previous) => previous + 1)}
      />
      <span class="zx-type-caption" style={{ color: "var(--zx-muted-foreground)", "padding-inline-start": "4px" }}>
        Copied {count()} {count() === 1 ? "time" : "times"}
      </span>
    </div>
  );
}
