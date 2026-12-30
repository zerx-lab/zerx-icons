import { InputMessage, InputMessageAttach } from "@zerx-ui/react";
import { useState } from "react";

export default function LeftSlot() {
  const [value, setValue] = useState("");
  const [files, setFiles] = useState<File[]>([]);

  return (
    <div style={{ width: "100%", maxWidth: 520 }}>
      <InputMessage
        value={value}
        onValueChange={setValue}
        files={files}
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
