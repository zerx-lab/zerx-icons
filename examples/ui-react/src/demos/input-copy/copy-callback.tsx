import { InputCopy } from "@zerx-ui/react";
import { useState } from "react";

export default function CopyCallback() {
  const [count, setCount] = useState(0);
  return (
    <div style={{ display: "flex", flexDirection: "column", gap: 8, width: 288, maxWidth: "100%" }}>
      <InputCopy
        label="Share link"
        value="https://ui.zerx.dev/components/input-copy"
        onCopy={() => setCount((previous) => previous + 1)}
      />
      <span className="zx-type-caption" style={{ color: "var(--zx-muted-foreground)", paddingInlineStart: 4 }}>
        Copied {count} {count === 1 ? "time" : "times"}
      </span>
    </div>
  );
}
