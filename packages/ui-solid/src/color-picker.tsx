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
import { menuPopupAttrs } from "@zerx-ui/core/menu";
import {
  createComputed,
  createSignal,
  For,
  Index,
  onMount,
  sharedConfig,
  Show,
  splitProps,
  untrack,
  useContext,
  type Accessor,
  type JSX,
} from "solid-js";
import { isServer } from "solid-js/web";
import {
  callHandler,
  createBehavior,
  createControllable,
  domAttrs,
  mergeRefs,
  SurfaceContext,
} from "./adapter.ts";
import { DropdownMenu, DropdownTrigger, MenuItem } from "./dropdown.tsx";
import { Icon } from "./icon.tsx";
import { createMenuPopup, MenuPopup, useMenu } from "./menu.tsx";
import { Popover } from "./popover.tsx";
import { Slider } from "./slider.tsx";
import { Tooltip, TooltipGroup } from "./tooltip.tsx";
import "@zerx-ui/core/styles/base.css";
import "@zerx-ui/core/styles/color-picker.css";

export type { ColorFormat, ColorSwatchItem, ParsedColor } from "@zerx-ui/core/color-picker";

export type ColorPickerProps = Omit<JSX.HTMLAttributes<HTMLDivElement>, "children" | "onChange" | "style"> & {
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
  style?: JSX.CSSProperties;
};

type ColorOptions = Pick<
  ColorPickerProps,
  "value" | "defaultValue" | "onValueChange" | "format" | "defaultFormat" | "onFormatChange"
>;

const colorOptionKeys = [
  "value",
  "defaultValue",
  "onValueChange",
  "format",
  "defaultFormat",
  "onFormatChange",
] as const satisfies readonly (keyof ColorOptions)[];

interface ColorController {
  model: Accessor<ColorModel>;
  change: (next: ColorState, as?: ColorFormat) => void;
  format: Accessor<ColorFormat>;
  selectFormat: (format: ColorFormat) => void;
}

function createColor(options: ColorOptions): ColorController {
  const [model, setModel] = createSignal(untrack(() => createColorModel(options.value ?? options.defaultValue ?? defaultColor)));
  createComputed(() => {
    const next = syncColorModel(model(), options.value);
    if (next !== model()) setModel(next);
  });
  const [format, setFormat] = createControllable<ColorFormat>(
    () => options.format,
    options.defaultFormat ?? "hex",
    (next) => options.onFormatChange?.(next),
  );
  function change(next: ColorState, as: ColorFormat = untrack(format)): void {
    const result = changeColor(untrack(model), next, as);
    setModel(result.model);
    options.onValueChange?.(result.value, result.parsed);
  }
  function selectFormat(next: ColorFormat): void {
    setFormat(next);
    // 颜色没变,按新格式再回调一次,让存字符串的一方保持同步。
    change(untrack(model), next);
  }
  return { model, change, format, selectFormat };
}

type PanelProps = Omit<JSX.HTMLAttributes<HTMLDivElement>, "children" | "onChange" | "style"> &
  Pick<ColorPickerProps, "swatches" | "hideEyedropper" | "formatOpen" | "defaultFormatOpen" | "size" | "style"> & {
    state: ColorController;
    inPopover?: boolean;
  };

export function ColorPicker(props: ColorPickerProps): JSX.Element {
  const [options, rest] = splitProps(props, colorOptionKeys);
  const state = createColor(options);
  return <Panel {...rest} state={state} />;
}

function Panel(props: PanelProps): JSX.Element {
  const substrate = useContext(SurfaceContext);
  if (props.inPopover) return <PanelBody {...props} substrate={substrate()} />;
  // 嵌在页面里时面板自己抬了一层,里面的弹层要在它之上;弹层里已经由 Popover 抬过。
  return (
    <SurfaceContext.Provider value={() => Math.max(substrate(), 3)}>
      <PanelBody {...props} substrate={substrate()} />
    </SurfaceContext.Provider>
  );
}

function PanelBody(props: PanelProps & { substrate: number }): JSX.Element {
  const [local, rest] = splitProps(props, [
    "state",
    "inPopover",
    "substrate",
    "swatches",
    "hideEyedropper",
    "formatOpen",
    "defaultFormatOpen",
    "size",
    "class",
    "style",
    "ref",
  ]);
  const { model, change, format } = local.state;
  const color = () => model().color;
  const [canPick, setCanPick] = createSignal(!isServer && !sharedConfig.context && eyedropperSupported());
  onMount(() => setCanPick(eyedropperSupported()));
  const square = createBehavior(colorSquareBehavior, () => ({
    s: color().s,
    v: color().v,
    onChange: (next: { s: number; v: number }) =>
      change({ color: { ...untrack(color), ...next }, okHue: untrack(model).okHue }),
  }));
  const attrs = () =>
    domAttrs(colorPanelAttrs({ size: local.size, substrate: local.substrate, popover: local.inPopover }));

  return (
    <div
      {...rest}
      {...attrs()}
      class={cx(attrs().class, local.class)}
      style={{ ...colorPanelStyle(color()), ...local.style }}
      ref={local.ref}
    >
      <div {...domAttrs(colorSquareAttrs())} ref={square.ref}>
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
        value={Math.round(color().h)}
        trackBackground="var(--zx-color-hue-track)"
        thumbColor="hsl(var(--zx-color-hue) 100% 50%)"
        thumbBorderColor="rgb(255 255 255 / 0.9)"
        onValueChange={(next) => change({ color: { ...untrack(color), h: Number(next) }, okHue: undefined })}
      />
      <Slider
        data-part="alpha"
        label="Alpha"
        size="compact"
        min={0}
        max={100}
        step={1}
        hideFill
        value={Math.round(color().a * 100)}
        trackBackground="var(--zx-color-alpha-track)"
        thumbColor="rgb(var(--zx-color-rgb))"
        thumbBorderColor="rgb(255 255 255 / 0.9)"
        onValueChange={(next) =>
          change({ color: { ...untrack(color), a: Number(next) / 100 }, okHue: untrack(model).okHue })
        }
      />
      <div data-part="row">
        <FormatMenu
          format={format()}
          onSelect={local.state.selectFormat}
          open={local.formatOpen}
          defaultOpen={local.defaultFormatOpen}
          size={local.size}
        />
        <Show when={canPick() && !local.hideEyedropper}>
          <button
            type="button"
            {...domAttrs(colorEyedropperAttrs())}
            onClick={() =>
              void pickScreenColor().then((picked) => {
                const next = picked && pickColor(untrack(model), picked);
                if (next) change(next);
              })
            }
          >
            <Icon glyph={eyedropper} />
          </button>
        </Show>
      </div>
      <Fields state={local.state} />
      <Show when={local.swatches && local.swatches.length > 0}>
        <Swatches
          swatches={local.swatches ?? []}
          model={model()}
          onPick={(picked) => {
            const next = pickColor(untrack(model), picked);
            if (next) change(next);
          }}
        />
      </Show>
    </div>
  );
}

const formats: ColorFormat[] = ["hex", "rgb", "hsl", "oklch"];

interface FormatProps {
  format: ColorFormat;
  onSelect: (format: ColorFormat) => void;
}

function FormatMenu(
  props: FormatProps & {
    open: boolean | undefined;
    defaultOpen: boolean | undefined;
    size: "default" | "compact" | undefined;
  },
): JSX.Element {
  const [open, setOpen] = createControllable<boolean>(() => props.open, props.defaultOpen ?? false);
  return (
    <DropdownMenu open={open()} onOpenChange={setOpen} size={props.size}>
      <DropdownTrigger>
        <button type="button" {...domAttrs(colorFormatAttrs())}>
          <span>{props.format.toUpperCase()}</span>
          <Icon glyph={chevronDown} />
        </button>
      </DropdownTrigger>
      <FormatList format={props.format} onSelect={props.onSelect} stealth={props.defaultOpen ?? false} />
    </DropdownMenu>
  );
}

function FormatList(props: FormatProps & { stealth: boolean }): JSX.Element {
  const root = useMenu();
  const substrate = useContext(SurfaceContext);
  // 随页面打开时不抢焦点,直到使用者自己进入菜单。
  const [stealth, setStealth] = createSignal(untrack(() => props.stealth));
  createComputed(() => {
    if (stealth() && !root.open()) setStealth(false);
  });
  const popup = createMenuPopup(root, () => ({ focus: stealth() ? "none" : "rows", shield: !stealth() }));
  return (
    <MenuPopup
      class="zx-color-format-menu"
      popup={popup}
      attrs={menuPopupAttrs({ id: root.id, sub: false, size: root.size(), substrate: substrate() })}
      onPointerDown={() => setStealth(false)}
    >
      <For each={formats}>
        {(each) => (
          <MenuItem
            value={each}
            label={each.toUpperCase()}
            checked={each === props.format}
            onSelect={() => props.onSelect(each)}
          />
        )}
      </For>
    </MenuPopup>
  );
}

function Fields(props: { state: ColorController }): JSX.Element {
  const { model, change, format } = props.state;
  return (
    <div data-part="fields" data-format={format()}>
      <TooltipGroup delayDuration={300}>
        <Show when={format() === "hex"}>
          <Tooltip content="Hex" sideOffset={8}>
            <label data-part="hex">
              <span aria-hidden="true">#</span>
              <HexInput
                text={hexText(model().color)}
                onCommit={(hex) => {
                  const next = pickColor(untrack(model), hex);
                  if (next) change(next);
                }}
              />
            </label>
          </Tooltip>
        </Show>
        {/* 透明度字段的 spec 各格式共用,按格式整组换节点。 */}
        <Show keyed when={format()}>
          {(current) => (
            <For each={colorChannels[current]}>
              {(spec) => (
                <Tooltip content={spec.label} sideOffset={8}>
                  <label data-part="channel">
                    <ChannelInput
                      spec={spec}
                      value={channelValue(model().color, spec.channel, model().okHue)}
                      onCommit={(next) => change(setChannel(untrack(model), spec, next))}
                    />
                  </label>
                </Tooltip>
              )}
            </For>
          )}
        </Show>
      </TooltipGroup>
    </div>
  );
}

function HexInput(props: { text: string; onCommit: (hex: string) => void }): JSX.Element {
  const behavior = createBehavior(colorHexBehavior, () => ({ text: props.text, onCommit: props.onCommit }));
  return (
    <input
      type="text"
      autocomplete="off"
      spellcheck={false}
      {...domAttrs(colorInputAttrs("Hex"))}
      ref={behavior.ref}
    />
  );
}

function ChannelInput(props: { spec: ChannelSpec; value: number; onCommit: (value: number) => void }): JSX.Element {
  const behavior = createBehavior(colorChannelBehavior, () => ({
    spec: props.spec,
    value: props.value,
    onCommit: props.onCommit,
  }));
  return (
    <input
      type="text"
      inputmode="decimal"
      autocomplete="off"
      {...domAttrs(colorInputAttrs(props.spec.label))}
      ref={behavior.ref}
    />
  );
}

function Swatches(props: {
  swatches: ColorSwatchItem[];
  model: ColorModel;
  onPick: (color: string) => void;
}): JSX.Element {
  const behavior = createBehavior(colorSwatchesBehavior, () => ({ onPick: props.onPick }));
  return (
    <div data-part="swatches" ref={behavior.ref}>
      <div data-part="highlight" aria-hidden="true" />
      <TooltipGroup delayDuration={300}>
        <Index each={props.swatches}>
          {(item) => {
            const swatch = () => swatchOf(item());
            const Cell = () => (
              <button
                type="button"
                {...domAttrs(
                  colorSwatchCellAttrs(
                    swatch().color,
                    swatch().label,
                    swatchSelected(props.model.color, swatch().color),
                  ),
                )}
              >
                {/* 省略 `#` 的 hex 不是合法 CSS,归一后再画;命名色原样。 */}
                <span data-part="chip" style={{ "--zx-swatch": normalizeColor(swatch().color) ?? swatch().color }} />
              </button>
            );
            return (
              <Show when={swatch().label} fallback={<Cell />}>
                {(label) => (
                  <Tooltip content={label()} sideOffset={2}>
                    <Cell />
                  </Tooltip>
                )}
              </Show>
            );
          }}
        </Index>
      </TooltipGroup>
    </div>
  );
}

export type ColorPickerPopoverProps = Omit<
  JSX.ButtonHTMLAttributes<HTMLButtonElement>,
  "value" | "defaultValue" | "onChange" | "children"
> &
  ColorOptions &
  Pick<ColorPickerProps, "swatches" | "hideEyedropper" | "formatOpen" | "defaultFormatOpen" | "size"> & {
    triggerLabel?: string;
    triggerLabelPosition?: "left" | "right";
    triggerShowValue?: boolean;
    triggerShowRemove?: boolean;
    onTriggerRemove?: () => void;
    open?: boolean;
    defaultOpen?: boolean;
    onOpenChange?: (open: boolean) => void;
  };

export function ColorPickerPopover(props: ColorPickerPopoverProps): JSX.Element {
  const [options, local, rest] = splitProps(props, colorOptionKeys, [
    "swatches",
    "hideEyedropper",
    "formatOpen",
    "defaultFormatOpen",
    "size",
    "triggerLabel",
    "triggerLabelPosition",
    "triggerShowValue",
    "triggerShowRemove",
    "onTriggerRemove",
    "open",
    "defaultOpen",
    "onOpenChange",
    "class",
    "onClick",
    "ref",
  ]);
  const state = createColor(options);
  const [open, setOpen] = createControllable<boolean>(
    () => local.open,
    local.defaultOpen ?? false,
    (next) => local.onOpenChange?.(next),
  );
  let trigger: HTMLButtonElement | undefined;
  let field: HTMLDivElement | undefined;
  let panel: HTMLDivElement | null = null;
  const color = () => state.model().color;
  const attrs = () => domAttrs(colorTriggerAttrs({ open: open(), size: local.size }));
  const labelPosition = () => local.triggerLabelPosition ?? "left";

  const Label = () => (
    <Show when={local.triggerLabel}>
      <span data-part="label">{local.triggerLabel}</span>
    </Show>
  );
  const Trigger = () => (
    <button
      type="button"
      {...rest}
      {...attrs()}
      class={cx(attrs().class, local.class)}
      ref={mergeRefs((node: HTMLButtonElement) => (trigger = node), local.ref)}
      onClick={(event) => {
        callHandler(local.onClick, event);
        if (!event.defaultPrevented) setOpen(!open());
      }}
    >
      <Show when={labelPosition() === "left"}>
        <Label />
      </Show>
      <ColorTile color={`#${hexText(color())}`} />
      <Show when={local.triggerShowValue ?? true}>
        <span data-part="hex">{triggerText(options.value, color())}</span>
      </Show>
      <Show when={labelPosition() === "right"}>
        <Label />
      </Show>
    </button>
  );
  const Field = () => {
    const behavior = createBehavior(colorFieldBehavior, () => ({}));
    return (
      <div
        {...domAttrs(colorFieldAttrs({ size: local.size }))}
        ref={(node) => {
          field = node;
          behavior.ref(node);
        }}
      >
        <div data-part="highlight" aria-hidden="true" />
        <Trigger />
        <button type="button" {...domAttrs(colorRemoveAttrs())} onClick={() => local.onTriggerRemove?.()}>
          <Icon glyph={close} />
        </button>
      </div>
    );
  };

  return (
    <>
      <Show when={local.triggerShowRemove} fallback={<Trigger />}>
        <Field />
      </Show>
      <Popover
        shield
        open={open()}
        onOpenChange={setOpen}
        anchor={() => (local.triggerShowRemove ? field : trigger)}
        initialFocus={() => panel?.querySelector<HTMLElement>("[data-part='square']")}
        returnFocus={() => trigger}
        panel={{ class: "zx-color-popover", size: local.size }}
        panelRef={(node) => (panel = node)}
      >
        <Panel
          state={state}
          inPopover
          swatches={local.swatches}
          hideEyedropper={local.hideEyedropper}
          formatOpen={local.formatOpen}
          defaultFormatOpen={local.defaultFormatOpen}
          size={local.size}
        />
      </Popover>
    </>
  );
}

export type ColorSwatchProps = Omit<JSX.ButtonHTMLAttributes<HTMLButtonElement>, "color" | "style"> & {
  color: string;
  size?: number;
  selected?: boolean;
  style?: JSX.CSSProperties;
};

export function ColorSwatch(props: ColorSwatchProps): JSX.Element {
  const [local, rest] = splitProps(props, ["color", "size", "selected", "class", "style"]);
  return (
    <button
      type="button"
      aria-label={`Select color ${local.color}`}
      aria-pressed={local.selected}
      {...rest}
      class={cx("zx-color-swatch", local.class)}
      data-selected={local.selected ? "" : undefined}
      style={{
        "--zx-swatch": local.color,
        width: `${local.size ?? 28}px`,
        height: `${local.size ?? 28}px`,
        ...local.style,
      }}
    />
  );
}

export type ColorTileProps = Omit<JSX.HTMLAttributes<HTMLSpanElement>, "color" | "style"> & {
  color: string;
  size?: number;
  style?: JSX.CSSProperties;
};

export function ColorTile(props: ColorTileProps): JSX.Element {
  const [local, rest] = splitProps(props, ["color", "size", "class", "style"]);
  return (
    <span
      aria-hidden="true"
      {...rest}
      class={cx("zx-color-tile", local.class)}
      style={{
        "--zx-swatch": local.color,
        width: `${local.size ?? 24}px`,
        height: `${local.size ?? 24}px`,
        ...local.style,
      }}
    />
  );
}
