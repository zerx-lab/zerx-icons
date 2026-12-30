import { signal, View } from "nsh";
import { InputMessage, InputMessageAttach, type ThumbnailFile } from "zerx-ui-nsh";

export default function LeftSlot() {
  const value = signal("");
  const files = signal<ThumbnailFile[]>([]);

  return (
    <View class="w-full max-w-[520px]">
      <InputMessage
        value={value()}
        onValueChange={(event) => value.set(event.value)}
        files={files()}
        onFilesChange={(event) => files.set(event.files)}
        leftSlot={<InputMessageAttach />}
        onSend={() => {
          value.set("");
          files.set([]);
        }}
      />
    </View>
  );
}
