/** 每个示例底部的“重放”:重建内容,受控状态一并清空。 */
import { signal, View, type JSX } from "nsh";
import { Button } from "zerx-ui-nsh";

export function Replay(props: { height: number; content: () => JSX.Element }) {
  const run = signal(0);
  return (
    <View class="w-full max-w-[520px] gap-3" style={{ minHeight: props.height }}>
      <Each of={[run()]}>{() => props.content()}</Each>
      <View class="mt-auto items-start">
        <Button variant="ghost" size="compact" onClick={() => run.set(run() + 1)}>
          Replay
        </Button>
      </View>
    </View>
  );
}
