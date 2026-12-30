import { cx } from "@zerx-ui/core/attrs";
import {
  sliderAttrs,
  sliderBehavior,
  sliderBubbleAttrs,
  sliderDesign,
  sliderEditorAttrs,
  sliderScale,
  sliderThumbAttrs,
  sliderValueWidth,
  type SliderScale,
  type SliderSize,
  type SliderValue,
  type SliderValuePosition,
  type SliderVariant,
} from "@zerx-ui/core/slider";
import { createMemo, createSignal, For, Index, mergeProps, Show, splitProps, type JSX } from "solid-js";
import { createBehavior, createControllable, domAttrs, mergeRefs } from "./adapter.ts";
import "@zerx-ui/core/styles/base.css";
import "@zerx-ui/core/styles/slider.css";

export type { SliderSize, SliderValue, SliderValuePosition, SliderVariant };

export type SliderProps = Omit<JSX.HTMLAttributes<HTMLDivElement>, "children" | "onChange" | "style"> & {
  value?: SliderValue;
  defaultValue?: SliderValue;
  onValueChange?: (value: SliderValue) => void;
  min?: number;
  max?: number;
  step?: number;
  steps?: number[];
  size?: SliderSize;
  variant?: SliderVariant;
  label?: string;
  formatValue?: (value: number) => string;
  disabled?: boolean;
  showSteps?: boolean;
  showValue?: boolean;
  valuePosition?: SliderValuePosition;
  hideFill?: boolean;
  trackBackground?: string;
  fillBackground?: string;
  thumbColor?: string;
  thumbBorderColor?: string;
  style?: JSX.CSSProperties;
};

function Bubble(): JSX.Element {
  return (
    <div {...domAttrs(sliderBubbleAttrs())}>
      <span data-part="bubble-text" />
      <span data-part="bubble-previous" />
    </div>
  );
}

function Dots(props: { scale: SliderScale; current?: number | undefined }): JSX.Element {
  return (
    <span data-part="dots">
      <For each={props.scale.stops()}>
        {(stop) => (
          <span
            data-part="dot"
            data-current={stop === props.current ? "" : undefined}
            style={{ "--zx-slider-p": props.scale.percent(stop) }}
          />
        )}
      </For>
    </span>
  );
}

export function Slider(props: SliderProps): JSX.Element {
  const [local, rest] = splitProps(props, [
    "value",
    "defaultValue",
    "onValueChange",
    "min",
    "max",
    "step",
    "steps",
    "size",
    "variant",
    "label",
    "formatValue",
    "disabled",
    "showSteps",
    "showValue",
    "valuePosition",
    "hideFill",
    "trackBackground",
    "fillBackground",
    "thumbColor",
    "thumbBorderColor",
    "class",
    "style",
    "ref",
  ]);
  const [outerSize, setOuterSize] = createSignal<SliderSize>("default");
  const design = createMemo(() => sliderDesign(local, outerSize()));
  const step = () => local.step ?? 1;
  const scale = createMemo(() => sliderScale({ min: local.min, max: local.max, step: step(), steps: local.steps }));
  const [current, setCurrent] = createControllable<SliderValue>(
    () => local.value,
    local.defaultValue ?? scale().min,
    (next) => local.onValueChange?.(next),
  );
  const range = () => Array.isArray(current());
  const values = createMemo(() => {
    const value = current();
    return Array.isArray(value) ? value : [value];
  });
  const variant = () => local.variant ?? "pips";
  const position = () => local.valuePosition ?? "left";
  const format = () => local.formatValue ?? String;
  const behavior = createBehavior(sliderBehavior, () => {
    // 行为不读这两项,但它们增减节点:读一下,让行为补画新节点。
    void local.showSteps;
    void local.hideFill;
    return {
      design: design(),
      values: values(),
      onValueChange: (next: number[]) =>
        setCurrent(range() ? [next[0] as number, next[1] as number] : (next[0] as number)),
      min: local.min,
      max: local.max,
      step: step(),
      steps: local.steps,
      disabled: local.disabled,
      variant: variant(),
      showValue: local.showValue,
      valuePosition: local.valuePosition,
      formatValue: local.formatValue,
      onSizeChange: setOuterSize,
    };
  });
  const thumb = (index: number) =>
    domAttrs(
      sliderThumbAttrs({
        index,
        values: values(),
        scale: scale(),
        label: local.label,
        disabled: local.disabled,
        formatValue: local.formatValue,
      }),
    );
  const root = mergeProps(
    rest,
    () =>
      domAttrs(
        sliderAttrs({
          design: design(),
          variant: variant(),
          values: values(),
          valuePosition: local.valuePosition,
          disabled: local.disabled,
          size: local.size,
          thumbBorder: local.thumbBorderColor !== undefined,
        }),
      ),
    {
      get class() {
        return cx("zx-slider", local.class);
      },
      get style(): JSX.CSSProperties {
        return {
          ...local.style,
          "--zx-slider-track": local.trackBackground,
          "--zx-slider-fill": local.fillBackground,
          "--zx-slider-thumb": local.thumbColor,
          "--zx-slider-thumb-border": local.thumbBorderColor,
        };
      },
    },
    // core 的 `Attrs` 把 `aria-*` 写成 `string`,合并后对不上 Solid 的字面量类型:只收窄类型。
  ) as JSX.HTMLAttributes<HTMLDivElement>;

  const Row = (): JSX.Element => {
    const text = () => format()(values()[0] ?? scale().min);
    const width = () => ({ "min-inline-size": `${sliderValueWidth(scale(), format())}ch` });
    return (
      <div {...root} ref={mergeRefs(behavior.ref, local.ref)}>
        <div data-part="hit">
          <div data-part="row">
            <Show when={variant() === "pips"}>
              <Dots scale={scale()} current={values()[0]} />
              <span data-part="mask" aria-hidden="true">
                <span data-part="mask-label">{local.label}</span>
                <span data-part="mask-value" style={width()}>
                  {text()}
                </span>
              </span>
            </Show>
            <span data-part="fill" />
            <span data-part="preview" />
            <span data-part="line" />
            <span data-part="label">{local.label}</span>
            <span data-part="number" style={width()}>
              {text()}
            </span>
            <Show when={variant() === "scrubber"}>
              <span data-part="grip" />
            </Show>
          </div>
        </div>
        <Bubble />
        <span {...thumb(0)} />
      </div>
    );
  };

  const ends = (end: () => number) => (
    <span data-part="sizer" aria-hidden="true">
      {local.label ? `${local.label}: ` : null}
      {format()(end())}
      <Show when={range()}>
        <span data-part="separator">–</span>
        {format()(end())}
      </Show>
    </span>
  );
  const number = () => (
    <Show when={(local.showValue ?? true) && position() !== "tooltip"}>
      <div data-part="value" data-zx-size="default">
        {ends(() => scale().min)}
        {ends(() => scale().max)}
        <span data-part="text">
          <Show when={local.label}>
            <span data-part="prefix">{local.label}: </span>
          </Show>
          <Index each={values()}>
            {(item, index) => (
              <>
                {index > 0 ? <span data-part="separator">–</span> : null}
                <span data-part="number" data-index={index}>
                  {format()(item())}
                </span>
                <input type="text" {...domAttrs(sliderEditorAttrs(index, range()))} />
              </>
            )}
          </Index>
        </span>
      </div>
    </Show>
  );
  const Compact = (): JSX.Element => {
    const before = () => position() === "left" || position() === "top";
    return (
      <div {...root} ref={mergeRefs(behavior.ref, local.ref)}>
        <Show when={before()}>{number()}</Show>
        <div data-part="area">
          <div data-part="hit">
            <span data-part="track">
              <Show when={!local.hideFill}>
                <span data-part="fill" />
              </Show>
              <span data-part="preview" />
            </span>
            <Show when={local.showSteps}>
              <Dots scale={scale()} />
            </Show>
            <Index each={values()}>
              {(_, index) => (
                <span {...thumb(index)}>
                  <span data-part="knob" />
                </span>
              )}
            </Index>
          </div>
          <Show when={local.showValue ?? true}>
            <Show when={position() === "tooltip"} fallback={<Bubble />}>
              <Index each={values()}>{() => <Bubble />}</Index>
            </Show>
          </Show>
        </div>
        <Show when={!before()}>{number()}</Show>
      </div>
    );
  };

  // 换设计即换一套子节点:旧分支销毁时行为一起销毁,新分支重建。
  return (
    <Show when={design() === "row"} fallback={<Compact />}>
      <Row />
    </Show>
  );
}
