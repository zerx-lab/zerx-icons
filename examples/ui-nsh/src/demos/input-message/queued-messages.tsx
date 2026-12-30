import { effect, signal, View } from "nsh";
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
  type ThumbnailFile,
} from "zerx-ui-nsh";
import { brief, photo } from "./sample-files";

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
  files?: ThumbnailFile[];
}

function Conversation(props: { playing: boolean }) {
  const turns = signal<Turn[]>([{ id: 0, from: "user", text: "Make this composer feel lighter" }]);
  const status = signal<InputMessageStatus>("submitted");
  const words = signal(0);
  const queue = signal(WAITING);
  const value = signal("");
  const files = signal<ThumbnailFile[]>([]);

  const append = (turn: Omit<Turn, "id">) => turns.set([...turns(), { ...turn, id: turns().length }]);

  // 假回复:先想 4 秒,再每 150ms 出一个词。
  effect(() => {
    if (!props.playing) return;
    const current = status();
    if (current === "submitted") {
      const timer = setTimeout(() => {
        status.set("streaming");
        words.set(1);
        append({ from: "assistant", text: REPLY[0] ?? "" });
      }, 4000);
      return () => clearTimeout(timer);
    }
    if (current !== "streaming") return;
    const count = words();
    const timer = setTimeout(() => {
      if (count >= REPLY.length) {
        status.set("idle");
        return;
      }
      words.set(count + 1);
      const text = REPLY.slice(0, count + 1).join(" ");
      turns.set(turns().map((turn, index) => (index === turns().length - 1 ? { ...turn, text } : turn)));
    }, 150);
    return () => clearTimeout(timer);
  });

  const without = (item: QueuedMessage) => queue().filter((entry) => entry.id !== item.id);

  return (
    <>
      <MessageScroller class="flex-1">
        <MessageScrollerContent
          busy={status() === "streaming"}
          class="gap-3"
          style={{ paddingBottom: queuedStackHeight(queue().length) + 16 }}
        >
          <Each of={turns()} key={(turn) => turn.id}>
            {(turn) => (
              <MessageScrollerItem anchor={turn().from === "user"}>
                <ChatMessage from={turn().from} files={turn().files}>
                  {turn().text}
                </ChatMessage>
              </MessageScrollerItem>
            )}
          </Each>
          <If when={status() === "submitted"}>
            <ThinkingIndicator />
          </If>
        </MessageScrollerContent>
        <MessageScrollerButton />
      </MessageScroller>
      {/* 零高的定位行:叠在输入框上方 8px。 */}
      <View class="relative z-10">
        <QueuedStack
          queue={queue()}
          bottom={8}
          morphToMessage
          onQueueChange={(event) => queue.set(event.queue)}
          onEdit={({ item }) => {
            queue.set(without(item));
            value.set(item.text);
            files.set(item.files);
          }}
          onRemove={({ item }) => queue.set(without(item))}
        />
      </View>
      <InputMessage
        value={value()}
        onValueChange={(event) => value.set(event.value)}
        files={files()}
        onFilesChange={(event) => files.set(event.files)}
        queue={queue()}
        onQueueChange={(event) => queue.set(event.queue)}
        showQueue={false}
        status={status()}
        leftSlot={<InputMessageAttach />}
        onStop={() => status.set("idle")}
        onSend={(message) => {
          append({ from: "user", text: message.value, files: message.files });
          status.set("submitted");
          // 出队的消息不动输入框里的草稿。
          if (!message.queuedId) {
            value.set("");
            files.set([]);
          }
        }}
      />
    </>
  );
}

export default function QueuedMessages() {
  const playing = signal(false);
  const run = signal(0);

  return (
    <View class="w-full max-w-[520px]" style={{ height: 408 }}>
      <View class="flex-row justify-end gap-1 pb-2">
        <Button variant="ghost" size="compact" onClick={() => playing.set(!playing())}>
          {playing() ? "Pause" : "Play"}
        </Button>
        <Button
          variant="ghost"
          size="compact"
          onClick={() => {
            playing.set(false);
            run.set(run() + 1);
          }}
        >
          Reset
        </Button>
      </View>
      <Each of={[run()]}>{() => <Conversation playing={playing()} />}</Each>
    </View>
  );
}
