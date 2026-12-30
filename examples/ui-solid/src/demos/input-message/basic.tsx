import { InputMessage } from "@zerx-ui/solid";
import { createSignal } from "solid-js";

export default function Basic() {
  const [value, setValue] = createSignal("");
  const [sent, setSent] = createSignal("");

  return (
    <div style={{ display: "flex", "flex-direction": "column", gap: "12px", width: "100%", "max-width": "520px" }}>
      <p style={{ margin: 0, "font-size": "13px", color: "var(--zx-muted-foreground)" }}>
        {sent() ? `You sent: ${sent()}` : "Nothing sent yet."}
      </p>
      <InputMessage
        value={value()}
        onValueChange={setValue}
        onSend={(text) => {
          setSent(text);
          setValue("");
        }}
      />
    </div>
  );
}
