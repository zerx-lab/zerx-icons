import { Scroll, Text, View, type JSX } from "nsh";
import { Surface } from "zerx-ui-nsh";

const widths = ["92%", "76%", "84%", "60%"] as const;

/** 骨架条,代表页面内容。 */
export function Bars(props: { count: number }) {
  return (
    <View class="w-full gap-2.5">
      {Array.from({ length: props.count }, (_, index) => (
        <View class="h-3 shrink-0 rounded bg-muted" style={{ width: widths[index % 4] }} />
      ))}
    </View>
  );
}

/** 模拟页面:页头、吸顶横幅、单独滚动的内容。 */
export function Page(props: { height: number; action: JSX.Element; banner: JSX.Element }) {
  return (
    <Surface class="w-[560px] max-w-full overflow-hidden border border-border/60 bg-background" style={{ height: props.height }}>
      <View class="h-11 shrink-0 flex-row items-center justify-between border-b border-border/60 px-4">
        <Text class="text-sm text-foreground">Dashboard</Text>
        {props.action}
      </View>
      {props.banner}
      <Scroll class="min-h-0 flex-1">
        <View class="p-4">
          <Bars count={18} />
        </View>
      </Scroll>
    </Surface>
  );
}
