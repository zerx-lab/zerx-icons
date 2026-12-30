import {
  Button,
  ChatMessage,
  InputMessage,
  InputMessageAttach,
  MessageScroller,
  MessageScrollerButton,
  MessageScrollerContent,
  MessageScrollerItem,
  QueuedStack,
  ThinkingIndicator,
  queuedStackHeight,
  type InputMessageStatus,
  type QueuedMessage,
} from "@zerx-ui/react";
import { useEffect, useState } from "react";
import { brief, photo } from "./sample-files.ts";

const REPLY =
  "Sure. I will start with the frame, then tune the spacing between the field and the action row so the composer reads as one surface.".split(
    " ",
  );

const WAITING: QueuedMessage[] = [
  { id: "mockups", text: "Match these mockups", files: [photo, brief] },
  { id: "spacing", text: "Tighten the spacing", files: [] },
  { id: "contrast", text: "Check color contrast across the dashboard and propose token values that pass", files: [] },
];

interface Turn {
  id: number;
  from: "user" | "assistant";
  text: string;
  files?: File[];
}

function Conversation({ playing }: { playing: boolean }) {
  const [turns, setTurns] = useState<Turn[]>([{ id: 0, from: "user", text: "Make this composer feel lighter" }]);
  const [status, setStatus] = useState<InputMessageStatus>("submitted");
  const [words, setWords] = useState(0);
  const [queue, setQueue] = useState(WAITING);
  const [value, setValue] = useState("");
  const [files, setFiles] = useState<File[]>([]);

  const append = (turn: Omit<Turn, "id">) => setTurns((all) => [...all, { ...turn, id: all.length }]);

  // 假回复:先想 4 秒,再每 150ms 出一个词。
  useEffect(() => {
    if (!playing) return;
    if (status === "submitted") {
      const timer = setTimeout(() => {
        setStatus("streaming");
        setWords(1);
        append({ from: "assistant", text: REPLY[0] ?? "" });
      }, 4000);
      return () => clearTimeout(timer);
    }
    if (status !== "streaming") return;
    const timer = setTimeout(() => {
      if (words >= REPLY.length) return setStatus("idle");
      setWords(words + 1);
      const text = REPLY.slice(0, words + 1).join(" ");
      setTurns((all) => all.map((turn, index) => (index === all.length - 1 ? { ...turn, text } : turn)));
    }, 150);
    return () => clearTimeout(timer);
  }, [playing, status, words]);

  const without = (item: QueuedMessage) => queue.filter((entry) => entry.id !== item.id);

  return (
    <>
      <MessageScroller style={{ flex: 1 }}>
        <MessageScrollerContent
          busy={status === "streaming"}
          style={{ gap: 12, paddingBottom: queuedStackHeight(queue.length) + 16 }}
        >
          {turns.map((turn) => (
            <MessageScrollerItem key={turn.id} anchor={turn.from === "user"}>
              <ChatMessage from={turn.from} files={turn.files}>
                {turn.text}
              </ChatMessage>
            </MessageScrollerItem>
          ))}
          {status === "submitted" && <ThinkingIndicator />}
        </MessageScrollerContent>
        <MessageScrollerButton />
      </MessageScroller>
      {/* 零高的定位行:叠在输入框上方 8px。 */}
      <div style={{ position: "relative" }}>
        <QueuedStack
          queue={queue}
          bottom={8}
          morphToMessage
          onQueueChange={setQueue}
          onEdit={(item) => {
            setQueue(without(item));
            setValue(item.text);
            setFiles(item.files);
          }}
          onRemove={(item) => setQueue(without(item))}
        />
      </div>
      <InputMessage
        value={value}
        onValueChange={setValue}
        files={files}
        onFilesChange={setFiles}
        queue={queue}
        onQueueChange={setQueue}
        showQueue={false}
        status={status}
        leftSlot={<InputMessageAttach />}
        onStop={() => setStatus("idle")}
        onSend={(text, attached, meta) => {
          append({ from: "user", text, files: attached });
          setStatus("submitted");
          // 出队的消息不动输入框里的草稿。
          if (!meta?.queuedId) {
            setValue("");
            setFiles([]);
          }
        }}
      />
    </>
  );
}

export default function QueuedMessages() {
  const [playing, setPlaying] = useState(false);
  const [run, setRun] = useState(0);

  return (
    <div style={{ display: "flex", flexDirection: "column", width: "100%", maxWidth: 520, height: 408 }}>
      <div style={{ display: "flex", justifyContent: "flex-end", gap: 4, paddingBottom: 8 }}>
        <Button variant="ghost" size="compact" onClick={() => setPlaying(!playing)}>
          {playing ? "Pause" : "Play"}
        </Button>
        <Button
          variant="ghost"
          size="compact"
          onClick={() => {
            setPlaying(false);
            setRun(run + 1);
          }}
        >
          Reset
        </Button>
      </div>
      <Conversation key={run} playing={playing} />
    </div>
  );
}
