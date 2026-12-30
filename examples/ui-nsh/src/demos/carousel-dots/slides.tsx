import { AnimatedValue, effect, reduceMotion, View } from "nsh";
import { Surface, Typography } from "zerx-ui-nsh";

export const pages = ["Home", "Search", "Library", "Settings"];

/** 换页时页名的水平位移。 */
const SHIFT = 24;
/** 与 moderate 档一致:进场用弹簧,退场 120ms 缓出。 */
const ENTER = { stiffness: 3330.31, damping: 115.42 };
const EXIT = { duration: 120, easing: "easeOut" } as const;

export interface Slide {
  index: number;
  /** 1:前进,新页名从前进方向一侧进来;-1:后退。 */
  direction: 1 | -1;
}

interface Props extends Slide {
  names: string[];
  onMouseEnter?: () => void;
  onMouseLeave?: () => void;
}

/** 160×160 的幻灯片框。换页时新旧页名同时过渡;减少动态效果时只淡入淡出。 */
export function Slides(props: Props) {
  return (
    <Surface class="size-40 overflow-hidden border border-border/60 bg-background">
      <View class="flex-1" onMouseEnter={() => props.onMouseEnter?.()} onMouseLeave={() => props.onMouseLeave?.()}>
        <Each of={props.names}>
          {(name, at) => <Label name={name()} active={at() === props.index} direction={props.direction} />}
        </Each>
      </View>
    </Surface>
  );
}

function Label(props: { name: string; active: boolean; direction: 1 | -1 }) {
  let shown = props.active;
  const x = new AnimatedValue(0);
  const opacity = new AnimatedValue(shown ? 1 : 0);

  effect(() => {
    const active = props.active;
    if (active === shown) return;
    shown = active;
    const shift = reduceMotion() ? 0 : SHIFT * props.direction;
    if (active) {
      x.set(shift);
      x.spring(0, ENTER);
      opacity.spring(1, ENTER);
    } else {
      x.timing(-shift, EXIT);
      opacity.timing(0, EXIT);
    }
  });

  return (
    <View
      class="absolute inset-0 items-center justify-center"
      style={{ opacity, transform: [{ translateX: x }] }}
      accessibilityElementsHidden={!props.active}
    >
      <Typography text={props.name} variant="title" />
    </View>
  );
}
