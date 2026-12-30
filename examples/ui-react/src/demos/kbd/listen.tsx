import { Button, KbdGroup, useKeyboardShortcut } from "@zerx-ui/react";
import { useRef, useState } from "react";

const SAVE = "mod+s";

export default function Listen() {
  const [saved, setSaved] = useState(0);
  const scope = useRef<HTMLDivElement>(null);
  const save = () => setSaved((count) => count + 1);
  useKeyboardShortcut(SAVE, save, { scope });

  return (
    <div ref={scope} style={{ display: "flex", flexDirection: "column", alignItems: "center", gap: 12 }}>
      <div style={{ display: "flex", gap: 8 }}>
        <input
          aria-label="Title"
          defaultValue="Weekly notes"
          style={{
            height: "var(--zx-control)",
            padding: "0 12px",
            border: "1px solid var(--zx-border)",
            borderRadius: "var(--zx-radius-control)",
            background: "transparent",
            color: "inherit",
            font: "inherit",
          }}
        />
        <Button variant="secondary" trailingIcon={<KbdGroup keys={SAVE} />} onClick={save}>
          Save
        </Button>
      </div>
      <p aria-live="polite" style={{ margin: 0, fontSize: 13, color: "var(--zx-muted-foreground)" }}>
        {saved === 0 ? "Nothing saved yet" : `Saved ${saved} ${saved === 1 ? "time" : "times"}`}
      </p>
    </div>
  );
}
