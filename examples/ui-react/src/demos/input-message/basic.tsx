import { InputMessage } from "@zerx-ui/react";
import { useState } from "react";

export default function Basic() {
  const [value, setValue] = useState("");
  const [sent, setSent] = useState("");

  return (
    <div style={{ display: "flex", flexDirection: "column", gap: 12, width: "100%", maxWidth: 520 }}>
      <p style={{ margin: 0, fontSize: 13, color: "var(--zx-muted-foreground)" }}>
        {sent ? `You sent: ${sent}` : "Nothing sent yet."}
      </p>
      <InputMessage
        value={value}
        onValueChange={setValue}
        onSend={(text) => {
          setSent(text);
          setValue("");
        }}
      />
    </div>
  );
}
