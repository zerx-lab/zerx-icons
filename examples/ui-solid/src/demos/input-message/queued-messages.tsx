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
} from "@zerx-ui/solid";
import { batch, createEffect, createSignal, Index, onCleanup, Show } from "solid-js";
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

function Conversation(props: { playing: boolean }) {
  const [turns, setTurns] = createSignal<Turn[]>([{ id: 0, from: "user", text: "Make this composer feel lighter" }]);
  const [status, setStatus] = createSignal<InputMessageStatus>("submitted");
  const [words, setWords] = createSignal(0);
  const [queue, setQueue] = createSignal(WAITING);
  const [value, setValue] = createSignal("");
  const [files, setFiles] = createSignal<File[]>([]);

  const append = (turn: Omit<Turn, "id">) => setTurns((all) => [...all, { ...turn, id: all.length }]);

  // 假回复:先想 4 秒,再每 150ms 出一个词。
  createEffect(() => {
    if (!props.playing) return;
    if (status() === "submitted") {
      const timer = setTimeout(() => {
        batch(() => {
          setStatus("streaming");
          setWords(1);
          append({ from: "assistant", text: REPLY[0] ?? "" });
        });
      }, 4000);
      onCleanup(() => clearTimeout(timer));
      return;
    }
    if (status() !== "streaming") return;
    const count = words();
    const timer = setTimeout(() => {
      if (count >= REPLY.length) return setStatus("idle");
      const text = REPLY.slice(0, count + 1).join(" ");
      batch(() => {
        setWords(count + 1);
        setTurns((all) => all.map((turn, index) => (index === all.length - 1 ? { ...turn, text } : turn)));
      });
    }, 150);
    onCleanup(() => clearTimeout(timer));
  });

  const without = (item: QueuedMessage) => queue().filter((entry) => entry.id !== item.id);

  return (
    <>
      <MessageScroller style={{ flex: 1 }}>
        <MessageScrollerContent
          busy={status() === "streaming"}
          style={{ gap: "12px", "padding-bottom": `${queuedStackHeight(queue().length) + 16}px` }}
        >
          {/* 消息只在末尾追加,按位置复用节点:逐词更新不重新进场。 */}
          <Index each={turns()}>
            {(turn) => (
              <MessageScrollerItem anchor={turn().from === "user"}>
                <ChatMessage from={turn().from} files={turn().files}>
                  {turn().text}
                </ChatMessage>
              </MessageScrollerItem>
            )}
          </Index>
          <Show when={status() === "submitted"}>
            <ThinkingIndicator />
          </Show>
        </MessageScrollerContent>
        <MessageScrollerButton />
      </MessageScroller>
      {/* 零高的定位行:叠在输入框上方 8px。 */}
      <div style={{ position: "relative" }}>
        <QueuedStack
          queue={queue()}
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
        value={value()}
        onValueChange={setValue}
        files={files()}
        onFilesChange={setFiles}
        queue={queue()}
        onQueueChange={setQueue}
        showQueue={false}
        status={status()}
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
  const [playing, setPlaying] = createSignal(false);
  const [run, setRun] = createSignal(1);

  return (
    <div style={{ display: "flex", "flex-direction": "column", width: "100%", "max-width": "520px", height: "408px" }}>
      <div style={{ display: "flex", "justify-content": "flex-end", gap: "4px", "padding-bottom": "8px" }}>
        <Button variant="ghost" size="compact" onClick={() => setPlaying(!playing())}>
          {playing() ? "Pause" : "Play"}
        </Button>
        <Button
          variant="ghost"
          size="compact"
          onClick={() => {
            setPlaying(false);
            setRun(run() + 1);
          }}
        >
          Reset
        </Button>
      </div>
      <Show when={run()} keyed>
        {(_run) => <Conversation playing={playing()} />}
      </Show>
    </div>
  );
}
