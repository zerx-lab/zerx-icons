import { InputMessage, InputMessageAttach } from "@zerx-ui/solid";
import { createSignal } from "solid-js";

export default function LeftSlot() {
  const [value, setValue] = createSignal("");
  const [files, setFiles] = createSignal<File[]>([]);

  return (
    <div style={{ width: "100%", "max-width": "520px" }}>
      <InputMessage
        value={value()}
        onValueChange={setValue}
        files={files()}
        onFilesChange={setFiles}
        leftSlot={<InputMessageAttach />}
        onSend={() => {
          setValue("");
          setFiles([]);
        }}
      />
    </div>
  );
}
