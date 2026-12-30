import { Button, InputMessage } from "@zerx-ui/solid";
import { createSignal } from "solid-js";

const MODELS = ["Fast", "Balanced", "Thorough"];

export default function RightSlot() {
  const [value, setValue] = createSignal("");
  const [model, setModel] = createSignal(1);

  return (
    <div style={{ width: "100%", "max-width": "520px" }}>
      <InputMessage
        value={value()}
        onValueChange={setValue}
        onSend={() => setValue("")}
        rightSlot={
          <Button variant="ghost" size="compact" onClick={() => setModel((model() + 1) % MODELS.length)}>
            {MODELS[model()]}
          </Button>
        }
      />
    </div>
  );
}
