import { Button, InputMessage } from "@zerx-ui/react";
import { useState } from "react";

const MODELS = ["Fast", "Balanced", "Thorough"];

export default function RightSlot() {
  const [value, setValue] = useState("");
  const [model, setModel] = useState(1);

  return (
    <div style={{ width: "100%", maxWidth: 520 }}>
      <InputMessage
        value={value}
        onValueChange={setValue}
        onSend={() => setValue("")}
        rightSlot={
          <Button variant="ghost" size="compact" onClick={() => setModel((model + 1) % MODELS.length)}>
            {MODELS[model]}
          </Button>
        }
      />
    </div>
  );
}
