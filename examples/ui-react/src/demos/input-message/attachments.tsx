import {
  Button,
  ChatMessage,
  InputMessage,
  InputMessageAttach,
  MessageScroller,
  MessageScrollerButton,
  MessageScrollerContent,
  MessageScrollerItem,
} from "@zerx-ui/react";
import { useState } from "react";
import { brief, photo } from "./sample-files.ts";

interface Sent {
  id: number;
  text: string;
  files: File[];
}

export default function Attachments() {
  const [value, setValue] = useState("");
  const [files, setFiles] = useState([photo, brief]);
  const [sent, setSent] = useState<Sent[]>([]);

  const reset = () => {
    setValue("");
    setFiles([photo, brief]);
    setSent([]);
  };

  return (
    <div style={{ display: "flex", flexDirection: "column", gap: 8, width: "100%", maxWidth: 520, height: 400 }}>
      <div style={{ display: "flex", justifyContent: "flex-end" }}>
        <Button variant="ghost" size="compact" onClick={reset}>
          Reset
        </Button>
      </div>
      <MessageScroller style={{ flex: 1 }}>
        <MessageScrollerContent style={{ gap: 12, padding: "4px 0" }}>
          {sent.map((message) => (
            <MessageScrollerItem key={message.id} anchor>
              <ChatMessage from="user" files={message.files}>
                {message.text}
              </ChatMessage>
            </MessageScrollerItem>
          ))}
        </MessageScrollerContent>
        <MessageScrollerButton />
      </MessageScroller>
      <InputMessage
        value={value}
        onValueChange={setValue}
        files={files}
        onFilesChange={setFiles}
        leftSlot={<InputMessageAttach />}
        onSend={(text, attached) => {
          setSent([...sent, { id: sent.length, text, files: attached }]);
          setValue("");
          setFiles([]);
        }}
      />
    </div>
  );
}
