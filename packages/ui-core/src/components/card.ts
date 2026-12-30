/**
 * Card 的框架无关部分。样式在 `styles/card.css`,手感记录在 `components/card/craft.md`。
 *
 * 状态:全部由使用者传属性决定。框架只需把 `CardGroup` 的选项经上下文传给卡片,
 * 把标题 id(框架生成)传给 `CardTitle`。
 *
 * 标记(各框架必须一致),`group` 是所在 `CardGroup` 的选项(单独的卡片为 `null`),
 * `state = cardState(options, group)`:
 *
 * ```
 * CardGroup
 * <div {...cardGroupAttrs(group)} style={cardGroupStyle(group)}>          ← cardGroupBehavior
 *   group.fluidHover !== false:  <div data-part="highlight" aria-hidden="true"></div>
 *   {children}
 * </div>
 *
 * Card
 * <div {...cardAttrs(options, group)}>
 *   options.selected:  <span {...cardPartAttrs("fill")} aria-hidden="true"></span>
 *   state.overlay:     <{state.overlay} {...cardOverlayAttrs(options, titleId)} {...state.native}></…>
 *   state.orientation === "inline" 且子元素里有 CardImage:
 *       {CardImage}<div {...cardPartAttrs("column")}>{其余子元素}</div>
 *     否则:  {children}
 *   options.dismissible:
 *     <button {...cardDismissAttrs()}>glyphs.close</button>              onClick → onDismiss
 * </div>
 *
 * CardHeader / CardContent / CardFooter / CardAction / CardDescription
 *   <div {...cardPartAttrs("header" | "content" | "footer" | "action" | "description")}>
 * CardTitle
 *   <div {...cardPartAttrs("title")} id={titleId}>
 *     <span data-part="title-sizer" aria-hidden="true">{children}</span>   半粗副本,占宽度
 *     <span data-part="title-text">{children}</span>
 *   </div>
 * CardMedia
 *   <span {...cardMediaAttrs({ logo, accent })}>
 *     有 logo(cardLogos(logo) 非空):
 *       <img data-part="logo" src alt={logoAlt} width={size} height={size}>
 *       两张时:<span data-part="link" aria-hidden="true"></span><img data-part="logo" src alt="" …>
 *     否则:{icon}
 *   </span>
 * CardImage
 *   <img {...cardPartAttrs("image")} src alt>
 * CardFeature
 *   <div {...cardPartAttrs("feature")}>
 *     icon:  <span data-part="feature-icon" aria-hidden="true">{icon}</span>
 *     <span data-part="feature-text">
 *       <span data-part="feature-title">{title}</span>
 *       <span data-part="feature-description">{description}</span>
 *     </span>
 *   </div>
 * CardButton,button = cardButtonState(options)
 *   <{button.tag} {...cardButtonAttrs(options)} {...button.native}>       ← cardButtonBehavior
 *     button.iconSide === "start":  <span data-part="icon" aria-hidden="true">{icon}</span>
 *     <span data-part="label">{children}</span>
 *     button.iconSide === "end":    同上
 *     options.external:  <span data-part="external" aria-hidden="true">glyphs.arrowRight</span>
 *   </{button.tag}>
 * ```
 *
 * - 覆盖元素与卡内按钮是兄弟节点,不互相嵌套;DOM 顺序就是 Tab 顺序。
 * - 使用者传的类名和原生属性写在各部件的根上。
 */
import { flag, type Attrs } from "../attrs";
import type { Behavior } from "../behavior";
import * as highlight from "../primitives/highlight";
import * as press from "../primitives/press";

export type CardOrientation = "card" | "inline";

export interface CardGroupOptions {
  /** 默认 `card`。 */
  orientation?: CardOrientation;
  /** 默认 1。 */
  columns?: number;
  /** 默认 `none`。 */
  border?: "none" | "outlined";
  separated?: boolean;
  /** 默认 `true`。 */
  fluidHover?: boolean;
}

export interface CardOptions {
  href?: string;
  external?: boolean;
  /** 是否传了 `onClick`。 */
  clickable?: boolean;
  label?: string;
  selected?: boolean;
  disabled?: boolean;
  dismissible?: boolean;
  /** 默认 `true`。 */
  dismissOnHover?: boolean;
  size?: "default" | "compact";
  /** 子元素里是否有 `CardImage`。 */
  image?: boolean;
}

export interface CardState {
  orientation: CardOrientation;
  /** 覆盖整卡的元素;不可点击或禁用时没有。 */
  overlay: "a" | "button" | null;
  native: { type?: "button"; href?: string; target?: "_blank"; rel?: "noopener noreferrer" };
}

export function cardState(options: CardOptions, group: CardGroupOptions | null): CardState {
  const { href, external, clickable, disabled } = options;
  const orientation = group?.orientation ?? "card";
  if (disabled || (href === undefined && !clickable)) return { orientation, overlay: null, native: {} };
  if (href === undefined) return { orientation, overlay: "button", native: { type: "button" } };
  return {
    orientation,
    overlay: "a",
    native: external ? { href, target: "_blank", rel: "noopener noreferrer" } : { href },
  };
}

export function cardGroupAttrs({ border, separated }: CardGroupOptions = {}): Attrs {
  return {
    class: "zx-card-group",
    "data-separated": flag(separated),
    "data-outlined": flag(border === "outlined"),
  };
}

export function cardGroupStyle({ columns = 1 }: CardGroupOptions = {}): { "--zx-card-columns": number } {
  return { "--zx-card-columns": columns };
}

export function cardAttrs(options: CardOptions, group: CardGroupOptions | null): Attrs {
  const { overlay, orientation } = cardState(options, group);
  const hoverable = overlay !== null && group?.fluidHover !== false;
  return {
    class: "zx-card",
    "data-orientation": orientation,
    "data-zx-size": options.size,
    // single:单独的卡;tile:分离且描边;bare:分离无框;cell:连成一块。
    "data-shape": !group ? "single" : !group.separated ? "cell" : group.border === "outlined" ? "tile" : "bare",
    // 只有点了有反应的卡进入共用高亮。
    "data-zx-item": flag(group !== null && hoverable),
    "data-hoverable": flag(hoverable),
    "data-selected": flag(options.selected),
    "data-disabled": flag(options.disabled),
    "data-image": flag(options.image),
    "data-dismissible": options.dismissible ? ((options.dismissOnHover ?? true) ? "hover" : "always") : undefined,
    "aria-disabled": options.disabled ? "true" : undefined,
  };
}

export function cardOverlayAttrs(options: CardOptions, titleId: string): Attrs {
  return {
    "data-part": "overlay",
    "aria-label": options.label,
    "aria-labelledby": options.label === undefined ? titleId : undefined,
    "aria-pressed": options.selected && options.href === undefined ? "true" : undefined,
  };
}

export function cardDismissAttrs(): Attrs {
  return { type: "button", "data-part": "dismiss", "aria-label": "Dismiss" };
}

export type CardPart =
  | "fill"
  | "column"
  | "header"
  | "content"
  | "footer"
  | "action"
  | "title"
  | "description"
  | "image"
  | "feature";

export function cardPartAttrs(name: CardPart): Attrs {
  return { "data-part": name };
}

export function cardLogos(logo: string | readonly [string, string] | undefined): readonly string[] {
  if (!logo) return [];
  return typeof logo === "string" ? [logo] : logo;
}

export function cardMediaAttrs({ logo, accent }: { logo?: boolean; accent?: boolean }): Attrs {
  return { "data-part": "media", "data-kind": logo ? "logo" : "icon", "data-accent": flag(accent && !logo) };
}

export type CardButtonVariant = "primary" | "secondary" | "ghost" | "link";

export interface CardButtonOptions {
  /** 默认 `ghost`。 */
  variant?: CardButtonVariant;
  href?: string;
  external?: boolean;
  /** 是否传了 `icon`。 */
  icon?: boolean;
  /** 默认:`external` 时 `end`,否则 `start`。 */
  iconPosition?: "start" | "end";
  /** 链接形式忽略它:要禁用就不要传 `href`。 */
  disabled?: boolean;
}

export interface CardButtonState {
  tag: "button" | "a";
  native: {
    type?: "button";
    disabled?: boolean;
    href?: string;
    target?: "_blank";
    rel?: "noopener noreferrer";
  };
  iconSide: "start" | "end" | null;
}

export function cardButtonState(options: CardButtonOptions): CardButtonState {
  const { href, external, icon, iconPosition, disabled } = options;
  const iconSide = icon ? (iconPosition ?? (external ? "end" : "start")) : null;
  if (href === undefined) return { tag: "button", native: { type: "button", disabled: Boolean(disabled) }, iconSide };
  return {
    tag: "a",
    native: external ? { href, target: "_blank", rel: "noopener noreferrer" } : { href },
    iconSide,
  };
}

export function cardButtonAttrs({ variant = "ghost" }: CardButtonOptions): Attrs {
  return { class: "zx-card-button", "data-variant": variant };
}

/** 按下色:指针与键盘都写 `data-pressed`。 */
export function cardButtonBehavior(
  root: HTMLElement,
  options: { disabled?: boolean } = {},
): Behavior<{ disabled?: boolean }> {
  return press.behavior(root, options);
}

export interface CardGroupBehaviorOptions {
  fluidHover?: boolean;
  columns?: number;
  separated?: boolean;
}

/**
 * 整组一个二维高亮,外加分隔线:不分离时每张卡画自己的下线与末端线
 * (`data-divider-bottom` / `data-divider-end`),紧邻亮着或选中卡片的线不画。
 */
export function cardGroupBehavior(
  root: HTMLElement,
  initial: CardGroupBehaviorOptions = {},
): Behavior<CardGroupBehaviorOptions> {
  let options = initial;
  let active: HTMLElement | null = null;
  let hover: highlight.HighlightHandle | null = null;

  function divide(): void {
    const cards = root.querySelectorAll<HTMLElement>(":scope > .zx-card");
    const columns = Math.max(1, options.columns ?? 1);
    const count = cards.length;
    const lastRow = Math.floor((count - 1) / columns);
    // 多张选中时只让出第一张旁边的线。
    let selected = -1;
    for (let i = 0; i < count && selected < 0; i++) if (cards[i]!.hasAttribute("data-selected")) selected = i;
    const lit = (i: number) => i === selected || (active !== null && cards[i] === active);
    cards.forEach((card, i) => {
      const divided = !options.separated && !lit(i);
      card.toggleAttribute("data-divider-bottom", divided && Math.floor(i / columns) < lastRow && !lit(i + columns));
      card.toggleAttribute(
        "data-divider-end",
        divided && i % columns < columns - 1 && i + 1 < count && !lit(i + 1),
      );
    });
  }

  const hoverOptions: highlight.HighlightOptions = {
    axis: "xy",
    followKeyboard: false,
    // 选中的卡照样悬停:高亮叠在选中底色上。
    isSelected: () => false,
    onActiveChange: (item) => {
      active = item;
      divide();
    },
  };

  function syncHover(): void {
    if (options.fluidHover === false) {
      hover?.destroy();
      hover = null;
      active = null;
    } else if (hover) hover.update(hoverOptions);
    else hover = highlight.behavior(root, hoverOptions);
  }

  const mutations = new MutationObserver(divide);
  mutations.observe(root, { childList: true, subtree: true, attributes: true, attributeFilter: ["data-selected"] });
  syncHover();
  divide();

  return {
    update(next) {
      options = next;
      syncHover();
      divide();
    },
    destroy() {
      mutations.disconnect();
      hover?.destroy();
    },
  };
}
