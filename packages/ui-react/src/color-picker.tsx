import "@zerx-ui/core/styles/base.css";
import "@zerx-ui/core/styles/color-picker.css";
import { cx } from "@zerx-ui/core/attrs";
import {
  changeColor,
  channelValue,
  colorChannelBehavior,
  colorChannels,
  colorEyedropperAttrs,
  colorFieldAttrs,
  colorFieldBehavior,
  colorFormatAttrs,
  colorHexBehavior,
  colorInputAttrs,
  colorPanelAttrs,
  colorPanelStyle,
  colorRemoveAttrs,
  colorSquareAttrs,
  colorSquareBehavior,
  colorSwatchCellAttrs,
  colorSwatchesBehavior,
  colorTriggerAttrs,
  createColorModel,
  defaultColor,
  eyedropperSupported,
  hexText,
  normalizeColor,
  pickColor,
  pickScreenColor,
  setChannel,
  swatchOf,
  swatchSelected,
  syncColorModel,
  triggerText,
  type ChannelSpec,
  type ColorFormat,
  type ColorModel,
  type ColorState,
  type ColorSwatchItem,
  type ParsedColor,
} from "@zerx-ui/core/color-picker";
import { chevronDown, close, eyedropper } from "@zerx-ui/core/glyphs";
import {
  useContext,
  useRef,
  useState,
  useSyncExternalStore,
  type ComponentPropsWithRef,
  type CSSProperties,
  type ReactNode,
  type RefObject,
} from "react";
import { reactProps, useBehavior, useControllable, useMergedRefs } from "./adapter.ts";
import { DropdownMenu, DropdownTrigger, MenuItem } from "./dropdown.tsx";
import { Icon } from "./icon.tsx";
import { MenuPopup, useMenuRoot } from "./menu.tsx";
import { Popover } from "./popover.tsx";
import { Slider } from "./slider.tsx";
import { SurfaceContext } from "./surface.ts";
import { Tooltip, TooltipGroup } from "./tooltip.tsx";

export type { ColorFormat, ColorSwatchItem, ParsedColor } from "@zerx-ui/core/color-picker";

export interface ColorPickerProps extends Omit<ComponentPropsWithRef<"div">, "defaultValue" | "onChange"> {
  value?: string;
  defaultValue?: string;
  onValueChange?: (value: string, parsed: ParsedColor) => void;
  format?: ColorFormat;
  defaultFormat?: ColorFormat;
  onFormatChange?: (format: ColorFormat) => void;
  swatches?: ColorSwatchItem[];
  hideEyedropper?: boolean;
  formatOpen?: boolean;
  defaultFormatOpen?: boolean;
  size?: "default" | "compact";
}

type ColorOptions = Pick<
  ColorPickerProps,
  "value" | "defaultValue" | "onValueChange" | "format" | "defaultFormat" | "onFormatChange"
>;

interface ColorController {
  model: ColorModel;
  /** 事件处理里读的最新状态。 */
  latest: RefObject<ColorModel>;
  change: (next: ColorState, as?: ColorFormat) => void;
  format: ColorFormat;
  selectFormat: (format: ColorFormat) => void;
}

function useColor({
  value,
  defaultValue = defaultColor,
  onValueChange,
  format,
  defaultFormat = "hex",
  onFormatChange,
}: ColorOptions): ColorController {
  const [stored, setModel] = useState(() => createColorModel(value ?? defaultValue));
  const model = syncColorModel(stored, value);
  if (model !== stored) setModel(model);
  const [currentFormat, setCurrentFormat] = useControllable(format, defaultFormat, onFormatChange);
  // 拖动中一帧里可能连着改几次,下一次要接着上一次的结果算。
  const latest = useRef(model);
  latest.current = model;
  function change(next: ColorState, as: ColorFormat = currentFormat): void {
    const result = changeColor(latest.current, next, as);
    latest.current = result.model;
    setModel(result.model);
    onValueChange?.(result.value, result.parsed);
  }
  function selectFormat(next: ColorFormat): void {
    setCurrentFormat(next);
    // 颜色没变,按新格式再回调一次,让存字符串的一方保持同步。
    change(latest.current, next);
  }
  return { model, latest, change, format: currentFormat, selectFormat };
}

interface PanelProps
  extends Omit<ComponentPropsWithRef<"div">, "defaultValue" | "onChange">,
    Pick<ColorPickerProps, "swatches" | "hideEyedropper" | "formatOpen" | "defaultFormatOpen" | "size"> {
  state: ColorController;
  inPopover?: boolean;
}

export function ColorPicker({
  value,
  defaultValue,
  onValueChange,
  format,
  defaultFormat,
  onFormatChange,
  ...props
}: ColorPickerProps): ReactNode {
  const state = useColor({ value, defaultValue, onValueChange, format, defaultFormat, onFormatChange });
  return <Panel {...props} state={state} />;
}

const subscribeNever = () => () => {};

function Panel({
  state,
  inPopover,
  swatches,
  hideEyedropper,
  formatOpen,
  defaultFormatOpen,
  size,
  className,
  style,
  ...props
}: PanelProps): ReactNode {
  const substrate = useContext(SurfaceContext);
  const { model, latest, change, format } = state;
  const { color } = model;
  const canPick = useSyncExternalStore(subscribeNever, eyedropperSupported, () => false);
  const [squareRef] = useBehavior(colorSquareBehavior, {
    s: color.s,
    v: color.v,
    onChange: (next) => change({ color: { ...latest.current.color, ...next }, okHue: latest.current.okHue }),
  });
  const attrs = reactProps(colorPanelAttrs({ size, substrate, popover: inPopover }));

  const panel = (
    <div
      {...props}
      {...attrs}
      className={cx(attrs.className, className)}
      style={{ ...(colorPanelStyle(color) as CSSProperties), ...style }}
    >
      <div {...reactProps(colorSquareAttrs())} ref={squareRef}>
        <span data-part="thumb" aria-hidden="true" />
        <span data-part="ghost" aria-hidden="true" />
      </div>
      <Slider
        data-part="hue"
        label="Hue"
        size="compact"
        min={0}
        max={360}
        step={1}
        hideFill
        value={Math.round(color.h)}
        trackBackground="var(--zx-color-hue-track)"
        thumbColor="hsl(var(--zx-color-hue) 100% 50%)"
        thumbBorderColor="rgb(255 255 255 / 0.9)"
        onValueChange={(next) => change({ color: { ...latest.current.color, h: Number(next) }, okHue: undefined })}
      />
      <Slider
        data-part="alpha"
        label="Alpha"
        size="compact"
        min={0}
        max={100}
        step={1}
        hideFill
        value={Math.round(color.a * 100)}
        trackBackground="var(--zx-color-alpha-track)"
        thumbColor="rgb(var(--zx-color-rgb))"
        thumbBorderColor="rgb(255 255 255 / 0.9)"
        onValueChange={(next) =>
          change({ color: { ...latest.current.color, a: Number(next) / 100 }, okHue: latest.current.okHue })
        }
      />
      <div data-part="row">
        <FormatMenu
          format={format}
          onSelect={state.selectFormat}
          open={formatOpen}
          defaultOpen={defaultFormatOpen}
          size={size}
        />
        {canPick && !hideEyedropper && (
          <button
            type="button"
            {...reactProps(colorEyedropperAttrs())}
            onClick={() =>
              void pickScreenColor().then((picked) => {
                const next = picked && pickColor(latest.current, picked);
                if (next) change(next);
              })
            }
          >
            <Icon glyph={eyedropper} />
          </button>
        )}
      </div>
      <Fields state={state} />
      {swatches && swatches.length > 0 && (
        <Swatches
          swatches={swatches}
          model={model}
          onPick={(picked) => {
            const next = pickColor(latest.current, picked);
            if (next) change(next);
          }}
        />
      )}
    </div>
  );
  // 嵌在页面里时面板自己抬了一层,里面的弹层要在它之上;弹层里已经由 Popover 抬过。
  return inPopover ? panel : <SurfaceContext value={Math.max(substrate, 3)}>{panel}</SurfaceContext>;
}

const formats: ColorFormat[] = ["hex", "rgb", "hsl", "oklch"];

function FormatMenu({
  format,
  onSelect,
  open,
  defaultOpen = false,
  size,
}: {
  format: ColorFormat;
  onSelect: (format: ColorFormat) => void;
  open: boolean | undefined;
  defaultOpen: boolean | undefined;
  size: "default" | "compact" | undefined;
}): ReactNode {
  const [current, setOpen] = useControllable(open, defaultOpen, undefined);
  return (
    <DropdownMenu open={current} onOpenChange={setOpen} size={size}>
      <DropdownTrigger>
        <button type="button" {...reactProps(colorFormatAttrs())}>
          <span>{format.toUpperCase()}</span>
          <Icon glyph={chevronDown} />
        </button>
      </DropdownTrigger>
      <FormatList format={format} onSelect={onSelect} stealth={defaultOpen} />
    </DropdownMenu>
  );
}

function FormatList({
  format,
  onSelect,
  stealth: initialStealth,
}: {
  format: ColorFormat;
  onSelect: (format: ColorFormat) => void;
  stealth: boolean;
}): ReactNode {
  const root = useMenuRoot();
  // 随页面打开时不抢焦点,直到使用者自己进入菜单。
  const [stealth, setStealth] = useState(initialStealth);
  if (stealth && !root.open) setStealth(false);
  return (
    <MenuPopup
      className="zx-color-format-menu"
      menu={root.menu}
      id={root.id}
      open={root.open}
      onOpenChange={root.setOpen}
      size={root.size}
      config={{ focus: stealth ? "none" : "rows", shield: !stealth }}
      onPointerDown={() => setStealth(false)}
    >
      {formats.map((each) => (
        <MenuItem
          key={each}
          value={each}
          label={each.toUpperCase()}
          checked={each === format}
          onSelect={() => onSelect(each)}
        />
      ))}
    </MenuPopup>
  );
}

function Fields({ state }: { state: ColorController }): ReactNode {
  const { model, latest, change, format } = state;
  return (
    <div data-part="fields" data-format={format}>
      <TooltipGroup delayDuration={300}>
        {format === "hex" && (
          <Tooltip content="Hex" sideOffset={8}>
            <label data-part="hex">
              <span aria-hidden="true">#</span>
              <HexInput
                text={hexText(model.color)}
                onCommit={(hex) => {
                  const next = pickColor(latest.current, hex);
                  if (next) change(next);
                }}
              />
            </label>
          </Tooltip>
        )}
        {colorChannels[format].map((spec) => (
          <Tooltip key={`${format}-${spec.channel}`} content={spec.label} sideOffset={8}>
            <label data-part="channel">
              <ChannelInput
                spec={spec}
                value={channelValue(model.color, spec.channel, model.okHue)}
                onCommit={(next) => change(setChannel(latest.current, spec, next))}
              />
            </label>
          </Tooltip>
        ))}
      </TooltipGroup>
    </div>
  );
}

function HexInput({ text, onCommit }: { text: string; onCommit: (hex: string) => void }): ReactNode {
  const [ref] = useBehavior(colorHexBehavior, { text, onCommit });
  return <input type="text" autoComplete="off" spellCheck={false} {...reactProps(colorInputAttrs("Hex"))} ref={ref} />;
}

function ChannelInput({
  spec,
  value,
  onCommit,
}: {
  spec: ChannelSpec;
  value: number;
  onCommit: (value: number) => void;
}): ReactNode {
  const [ref] = useBehavior(colorChannelBehavior, { spec, value, onCommit });
  return (
    <input type="text" inputMode="decimal" autoComplete="off" {...reactProps(colorInputAttrs(spec.label))} ref={ref} />
  );
}

function Swatches({
  swatches,
  model,
  onPick,
}: {
  swatches: ColorSwatchItem[];
  model: ColorModel;
  onPick: (color: string) => void;
}): ReactNode {
  const [ref] = useBehavior(colorSwatchesBehavior, { onPick });
  return (
    <div data-part="swatches" ref={ref}>
      <div data-part="highlight" aria-hidden="true" />
      <TooltipGroup delayDuration={300}>
        {swatches.map((item, index) => {
          const { color, label } = swatchOf(item);
          const cell = (
            <button
              key={index}
              type="button"
              {...reactProps(colorSwatchCellAttrs(color, label, swatchSelected(model.color, color)))}
            >
              {/* 省略 `#` 的 hex 不是合法 CSS,归一后再画;命名色原样。 */}
              <span data-part="chip" style={{ "--zx-swatch": normalizeColor(color) ?? color } as CSSProperties} />
            </button>
          );
          return label ? (
            <Tooltip key={index} content={label} sideOffset={2}>
              {cell}
            </Tooltip>
          ) : (
            cell
          );
        })}
      </TooltipGroup>
    </div>
  );
}

export interface ColorPickerPopoverProps
  extends Omit<ComponentPropsWithRef<"button">, "value" | "defaultValue" | "onChange">,
    ColorOptions,
    Pick<ColorPickerProps, "swatches" | "hideEyedropper" | "formatOpen" | "defaultFormatOpen" | "size"> {
  triggerLabel?: string;
  triggerLabelPosition?: "left" | "right";
  triggerShowValue?: boolean;
  triggerShowRemove?: boolean;
  onTriggerRemove?: () => void;
  open?: boolean;
  defaultOpen?: boolean;
  onOpenChange?: (open: boolean) => void;
}

export function ColorPickerPopover({
  value,
  defaultValue,
  onValueChange,
  format,
  defaultFormat,
  onFormatChange,
  swatches,
  hideEyedropper,
  formatOpen,
  defaultFormatOpen,
  size,
  triggerLabel,
  triggerLabelPosition = "left",
  triggerShowValue = true,
  triggerShowRemove = false,
  onTriggerRemove,
  open: openProp,
  defaultOpen = false,
  onOpenChange,
  className,
  onClick,
  ref,
  ...props
}: ColorPickerPopoverProps): ReactNode {
  const state = useColor({ value, defaultValue, onValueChange, format, defaultFormat, onFormatChange });
  const [open, setOpen] = useControllable(openProp, defaultOpen, onOpenChange);
  const trigger = useRef<HTMLButtonElement>(null);
  const panel = useRef<HTMLDivElement>(null);
  const [fieldRef] = useBehavior(colorFieldBehavior, {}, triggerShowRemove);
  const field = useRef<HTMLDivElement>(null);
  const fieldRefs = useMergedRefs<HTMLDivElement>(field, fieldRef);
  const triggerRef = useMergedRefs<HTMLButtonElement>(trigger, ref);
  const { color } = state.model;
  const attrs = reactProps(colorTriggerAttrs({ open, size }));
  const label = triggerLabel && <span data-part="label">{triggerLabel}</span>;

  const button = (
    <button
      type="button"
      {...props}
      {...attrs}
      className={cx(attrs.className, className)}
      ref={triggerRef}
      onClick={(event) => {
        onClick?.(event);
        if (!event.defaultPrevented) setOpen(!open);
      }}
    >
      {triggerLabelPosition === "left" && label}
      <ColorTile color={`#${hexText(color)}`} />
      {triggerShowValue && <span data-part="hex">{triggerText(value, color)}</span>}
      {triggerLabelPosition === "right" && label}
    </button>
  );

  return (
    <>
      {triggerShowRemove ? (
        <div {...reactProps(colorFieldAttrs({ size }))} ref={fieldRefs}>
          <div data-part="highlight" aria-hidden="true" />
          {button}
          <button type="button" {...reactProps(colorRemoveAttrs())} onClick={onTriggerRemove}>
            <Icon glyph={close} />
          </button>
        </div>
      ) : (
        button
      )}
      <Popover
        shield
        open={open}
        onOpenChange={setOpen}
        anchor={() => (triggerShowRemove ? field.current : trigger.current)}
        initialFocus={() => panel.current?.querySelector<HTMLElement>("[data-part='square']")}
        returnFocus={() => trigger.current}
        panel={{ class: "zx-color-popover", size }}
        panelRef={panel}
      >
        <Panel
          state={state}
          inPopover
          swatches={swatches}
          hideEyedropper={hideEyedropper}
          formatOpen={formatOpen}
          defaultFormatOpen={defaultFormatOpen}
          size={size}
        />
      </Popover>
    </>
  );
}

export interface ColorSwatchProps extends Omit<ComponentPropsWithRef<"button">, "color"> {
  color: string;
  size?: number;
  selected?: boolean;
}

export function ColorSwatch({ color, size = 28, selected, className, style, ...props }: ColorSwatchProps): ReactNode {
  return (
    <button
      type="button"
      aria-label={`Select color ${color}`}
      aria-pressed={selected}
      {...props}
      className={cx("zx-color-swatch", className)}
      data-selected={selected ? "" : undefined}
      style={{ "--zx-swatch": color, width: size, height: size, ...style } as CSSProperties}
    />
  );
}

export interface ColorTileProps extends Omit<ComponentPropsWithRef<"span">, "color"> {
  color: string;
  size?: number;
}

export function ColorTile({ color, size = 24, className, style, ...props }: ColorTileProps): ReactNode {
  return (
    <span
      aria-hidden="true"
      {...props}
      className={cx("zx-color-tile", className)}
      style={{ "--zx-swatch": color, width: size, height: size, ...style } as CSSProperties}
    />
  );
}
