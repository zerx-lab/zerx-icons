import { Button, createKeyboardShortcut, KbdGroup } from "@zerx-ui/solid";
import { createSignal } from "solid-js";

const SAVE = "mod+s";

export default function Listen() {
  const [saved, setSaved] = createSignal(0);
  let scope!: HTMLDivElement;
  const save = () => setSaved((count) => count + 1);
  createKeyboardShortcut(SAVE, save, { scope: () => scope });

  return (
    <div ref={scope} style={{ display: "flex", "flex-direction": "column", "align-items": "center", gap: "12px" }}>
      <div style={{ display: "flex", gap: "8px" }}>
        <input
          aria-label="Title"
          value="Weekly notes"
          style={{
            height: "var(--zx-control)",
            padding: "0 12px",
            border: "1px solid var(--zx-border)",
            "border-radius": "var(--zx-radius-control)",
            background: "transparent",
            color: "inherit",
            font: "inherit",
          }}
        />
        <Button variant="secondary" trailingIcon={<KbdGroup keys={SAVE} />} onClick={save}>
          Save
        </Button>
      </div>
      <p aria-live="polite" style={{ margin: 0, "font-size": "13px", color: "var(--zx-muted-foreground)" }}>
        {saved() === 0 ? "Nothing saved yet" : `Saved ${saved()} ${saved() === 1 ? "time" : "times"}`}
      </p>
    </div>
  );
}
