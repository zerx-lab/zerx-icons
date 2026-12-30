import "@zerx-ui/core/styles/base.css";
import "@zerx-ui/core/styles/slider.css";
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
import { Fragment, useState, type CSSProperties, type HTMLAttributes, type ReactNode, type Ref } from "react";
import { reactProps, useBehavior, useControllable, useMergedRefs } from "./adapter.ts";

export type { SliderSize, SliderValue, SliderValuePosition, SliderVariant } from "@zerx-ui/core/slider";

export interface SliderProps extends Omit<HTMLAttributes<HTMLDivElement>, "children" | "defaultValue" | "onChange"> {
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
  ref?: Ref<HTMLDivElement>;
}

function Bubble(): ReactNode {
  return (
    <div {...reactProps(sliderBubbleAttrs())}>
      <span data-part="bubble-text" />
      <span data-part="bubble-previous" />
    </div>
  );
}

function Dots({ scale, current }: { scale: SliderScale; current?: number }): ReactNode {
  return (
    <span data-part="dots">
      {scale.stops().map((stop) => (
        <span
          key={stop}
          data-part="dot"
          data-current={stop === current ? "" : undefined}
          style={{ "--zx-slider-p": scale.percent(stop) } as CSSProperties}
        />
      ))}
    </span>
  );
}

export function Slider({
  value,
  defaultValue,
  onValueChange,
  min,
  max,
  step = 1,
  steps,
  size,
  variant = "pips",
  label,
  formatValue,
  disabled,
  showSteps,
  showValue,
  valuePosition,
  hideFill,
  trackBackground,
  fillBackground,
  thumbColor,
  thumbBorderColor,
  className,
  style,
  ref,
  ...props
}: SliderProps): ReactNode {
  const [outerSize, setOuterSize] = useState<SliderSize>("default");
  const design = sliderDesign(
    {
      value,
      defaultValue,
      size,
      steps,
      showSteps,
      showValue,
      valuePosition,
      trackBackground,
      fillBackground,
      hideFill,
      thumbColor,
      thumbBorderColor,
    },
    outerSize,
  );
  const scale = sliderScale({ min, max, step, steps });
  const [current, setCurrent] = useControllable<SliderValue>(value, defaultValue ?? scale.min, onValueChange);
  const range = Array.isArray(current);
  const values = Array.isArray(current) ? current : [current];
  const position = valuePosition ?? "left";
  const [behaviorRef] = useBehavior(sliderBehavior, {
    design,
    values,
    onValueChange: (next) => setCurrent(range ? [next[0] as number, next[1] as number] : (next[0] as number)),
    min,
    max,
    step,
    steps,
    disabled,
    variant,
    showValue,
    valuePosition,
    formatValue,
    onSizeChange: setOuterSize,
  });
  const rootRef = useMergedRefs<HTMLDivElement>(behaviorRef, ref);
  const attrs = reactProps(
    sliderAttrs({
      design,
      variant,
      values,
      valuePosition,
      disabled,
      size,
      thumbBorder: thumbBorderColor !== undefined,
    }),
  );
  const format = formatValue ?? String;
  const thumbs = values.map((_, index) =>
    reactProps(sliderThumbAttrs({ index, values, scale, label, disabled, formatValue })),
  );
  const root = {
    ...props,
    ...attrs,
    className: cx(attrs.className, className),
    style: {
      ...style,
      "--zx-slider-track": trackBackground,
      "--zx-slider-fill": fillBackground,
      "--zx-slider-thumb": thumbColor,
      "--zx-slider-thumb-border": thumbBorderColor,
    } as CSSProperties,
  };

  // 换设计即换一套子节点,按设计区分 key 让行为重建。
  if (design === "row") {
    const text = format(values[0] ?? scale.min);
    const width = { minInlineSize: `${sliderValueWidth(scale, format)}ch` };
    return (
      <div key={design} {...root} ref={rootRef}>
        <div data-part="hit">
          <div data-part="row">
            {variant === "pips" && (
              <>
                <Dots scale={scale} current={values[0]} />
                <span data-part="mask" aria-hidden="true">
                  <span data-part="mask-label">{label}</span>
                  <span data-part="mask-value" style={width}>
                    {text}
                  </span>
                </span>
              </>
            )}
            <span data-part="fill" />
            <span data-part="preview" />
            <span data-part="line" />
            <span data-part="label">{label}</span>
            <span data-part="number" style={width}>
              {text}
            </span>
            {variant === "scrubber" && <span data-part="grip" />}
          </div>
        </div>
        <Bubble />
        <span {...thumbs[0]} />
      </div>
    );
  }

  const ends = (end: number) => (
    <span data-part="sizer" aria-hidden="true">
      {label ? `${label}: ` : null}
      {format(end)}
      {range && (
        <>
          <span data-part="separator">–</span>
          {format(end)}
        </>
      )}
    </span>
  );
  const number = (showValue ?? true) && position !== "tooltip" && (
    <div data-part="value" data-zx-size="default">
      {ends(scale.min)}
      {ends(scale.max)}
      <span data-part="text">
        {label && <span data-part="prefix">{label}: </span>}
        {values.map((item, index) => {
          const { inputmode, ...editor } = sliderEditorAttrs(index, range);
          return (
            <Fragment key={index}>
              {index > 0 && <span data-part="separator">–</span>}
              <span data-part="number" data-index={index}>
                {format(item)}
              </span>
              <input type="text" {...reactProps(editor)} inputMode={inputmode} />
            </Fragment>
          );
        })}
      </span>
    </div>
  );
  const before = position === "left" || position === "top";

  return (
    <div key={design} {...root} ref={rootRef}>
      {before && number}
      <div data-part="area">
        <div data-part="hit">
          <span data-part="track">
            {!hideFill && <span data-part="fill" />}
            <span data-part="preview" />
          </span>
          {showSteps && <Dots scale={scale} />}
          {thumbs.map((thumb, index) => (
            <span key={index} {...thumb}>
              <span data-part="knob" />
            </span>
          ))}
        </div>
        {(showValue ?? true) &&
          (position === "tooltip" ? values.map((_, index) => <Bubble key={index} />) : <Bubble />)}
      </div>
      {!before && number}
    </div>
  );
}
