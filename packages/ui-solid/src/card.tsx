import { cx } from "@zerx-ui/core/attrs";
import {
  cardAttrs,
  cardButtonAttrs,
  cardButtonBehavior,
  cardButtonState,
  cardDismissAttrs,
  cardGroupAttrs,
  cardGroupBehavior,
  cardGroupStyle,
  cardLogos,
  cardMediaAttrs,
  cardOverlayAttrs,
  cardPartAttrs,
  cardState,
  type CardButtonOptions,
  type CardGroupOptions,
  type CardOptions,
  type CardPart,
} from "@zerx-ui/core/card";
import { arrowRight, close } from "@zerx-ui/core/glyphs";
import {
  children,
  createContext,
  createMemo,
  createUniqueId,
  Show,
  splitProps,
  useContext,
  type JSX,
} from "solid-js";
import { Dynamic } from "solid-js/web";
import { createBehavior, domAttrs, mergeRefs } from "./adapter.ts";
import { Icon } from "./icon.tsx";
import "@zerx-ui/core/styles/base.css";
import "@zerx-ui/core/styles/card.css";

export type { CardButtonVariant, CardOrientation } from "@zerx-ui/core/card";

const CardGroupContext = createContext<CardGroupOptions | null>(null);

interface CardContextValue {
  /** 卡片标题的 id,覆盖元素用它做可访问名称。 */
  titleId: string;
  /** `CardImage` 渲染出的节点,卡片据此在直接子元素里认出它(服务端同样有效)。 */
  images: WeakSet<object>;
}

const CardContext = createContext<CardContextValue>();

export type CardGroupProps = JSX.HTMLAttributes<HTMLDivElement> & CardGroupOptions;

export function CardGroup(props: CardGroupProps): JSX.Element {
  const [local, rest] = splitProps(props, [
    "orientation",
    "columns",
    "border",
    "separated",
    "fluidHover",
    "class",
    "style",
    "children",
    "ref",
  ]);
  const behavior = createBehavior(cardGroupBehavior, () => ({
    fluidHover: local.fluidHover,
    columns: local.columns,
    separated: local.separated,
  }));
  const style = (): JSX.CSSProperties | string => {
    const own = cardGroupStyle(local);
    if (typeof local.style !== "string") return { ...own, ...local.style };
    return `--zx-card-columns:${own["--zx-card-columns"]};${local.style}`;
  };

  return (
    <div
      {...rest}
      {...domAttrs(cardGroupAttrs(local))}
      class={cx("zx-card-group", local.class)}
      style={style()}
      ref={mergeRefs(behavior.ref, local.ref)}
    >
      <Show when={local.fluidHover !== false}>
        <div data-part="highlight" aria-hidden="true" />
      </Show>
      <CardGroupContext.Provider value={local}>{local.children}</CardGroupContext.Provider>
    </div>
  );
}

export type CardProps = Omit<JSX.HTMLAttributes<HTMLDivElement>, "onClick"> &
  Omit<CardOptions, "clickable" | "image"> & {
    /** 让整张卡片成为按钮;有 `href` 时挂在链接上。 */
    onClick?: JSX.EventHandlerUnion<HTMLElement, MouseEvent>;
    /** 按下关闭按钮时调用,移除卡片由调用方完成。 */
    onDismiss?: () => void;
  };

export function Card(props: CardProps): JSX.Element {
  const context: CardContextValue = { titleId: createUniqueId(), images: new WeakSet() };
  return (
    <CardContext.Provider value={context}>
      <CardRoot {...props} />
    </CardContext.Provider>
  );
}

/** 子元素要在 `CardContext` 里解析,根元素的属性又依赖解析结果,所以单独一层。 */
function CardRoot(props: CardProps): JSX.Element {
  const group = useContext(CardGroupContext);
  const card = useContext(CardContext)!;
  const [local, rest] = splitProps(props, [
    "onClick",
    "onDismiss",
    "href",
    "external",
    "label",
    "selected",
    "disabled",
    "dismissible",
    "dismissOnHover",
    "size",
    "class",
    "children",
  ]);
  const parts = children(() => local.children);
  const image = createMemo(() =>
    parts.toArray().find((part) => typeof part === "object" && part !== null && card.images.has(part)),
  );
  const options = (): CardOptions => ({
    href: local.href,
    external: local.external,
    clickable: Boolean(local.onClick),
    label: local.label,
    selected: local.selected,
    disabled: local.disabled,
    dismissible: local.dismissible,
    dismissOnHover: local.dismissOnHover,
    size: local.size,
    image: image() !== undefined,
  });
  const state = createMemo(() => cardState(options(), group));
  const split = createMemo(() => image() !== undefined && state().orientation === "inline");

  const shell = (content: () => JSX.Element) => (
    <div {...rest} {...domAttrs(cardAttrs(options(), group))} class={cx("zx-card", local.class)}>
      <Show when={local.selected}>
        <span {...domAttrs(cardPartAttrs("fill"))} aria-hidden="true" />
      </Show>
      <Show when={state().overlay}>
        {(overlay) => (
          <Dynamic
            // 断言只为类型:`a` 与 `button` 的属性类型取并集后对不上展开进来的属性。
            component={overlay() as "button"}
            {...domAttrs(cardOverlayAttrs(options(), card.titleId))}
            {...state().native}
            onClick={local.onClick}
          />
        )}
      </Show>
      {content()}
      <Show when={local.dismissible}>
        <button {...domAttrs(cardDismissAttrs())} onClick={() => local.onDismiss?.()}>
          <Icon glyph={close} />
        </button>
      </Show>
    </div>
  );

  // 图片与内容列的切换连根元素一起换:节点只在新旧两个根之间移动,不会被旧根的对账摘掉。
  return (
    <Show when={split()} fallback={shell(parts)}>
      {shell(() => (
        <>
          {image()}
          <div {...domAttrs(cardPartAttrs("column"))}>{parts.toArray().filter((part) => part !== image())}</div>
        </>
      ))}
    </Show>
  );
}

export type CardSectionProps = JSX.HTMLAttributes<HTMLDivElement>;

function section(props: CardSectionProps, part: CardPart): JSX.Element {
  return <div {...props} {...domAttrs(cardPartAttrs(part))} />;
}

export function CardHeader(props: CardSectionProps): JSX.Element {
  return section(props, "header");
}

export function CardContent(props: CardSectionProps): JSX.Element {
  return section(props, "content");
}

export function CardFooter(props: CardSectionProps): JSX.Element {
  return section(props, "footer");
}

export function CardAction(props: CardSectionProps): JSX.Element {
  return section(props, "action");
}

export function CardDescription(props: CardSectionProps): JSX.Element {
  return section(props, "description");
}

export function CardTitle(props: CardSectionProps): JSX.Element {
  const card = useContext(CardContext);
  const [local, rest] = splitProps(props, ["children"]);
  return (
    <div id={card?.titleId} {...rest} {...domAttrs(cardPartAttrs("title"))}>
      <span data-part="title-sizer" aria-hidden="true">
        {local.children}
      </span>
      <span data-part="title-text">{local.children}</span>
    </div>
  );
}

export type CardMediaProps = Omit<JSX.HTMLAttributes<HTMLSpanElement>, "children"> & {
  /** 放在浅色方块里的图标;传了 `logo` 时忽略。 */
  icon?: JSX.Element;
  /** 图片地址;两个时显示为连线的一对。 */
  logo?: string | readonly [string, string];
  logoAlt?: string;
  /** logo 边长,默认 22。 */
  size?: number;
  /** 图标方块用强调色,仅在卡片没有悬停底色时生效。 */
  accent?: boolean;
};

export function CardMedia(props: CardMediaProps): JSX.Element {
  const [local, rest] = splitProps(props, ["icon", "logo", "logoAlt", "size", "accent", "class"]);
  const logos = createMemo(() => cardLogos(local.logo));
  return (
    <span
      {...rest}
      {...domAttrs(cardMediaAttrs({ logo: logos()[0] !== undefined, accent: local.accent }))}
      class={local.class}
    >
      <Show when={logos()[0] !== undefined} fallback={local.icon}>
        <img data-part="logo" src={logos()[0]} alt={local.logoAlt ?? ""} width={local.size ?? 22} height={local.size ?? 22} />
        <Show when={logos()[1] !== undefined}>
          <span data-part="link" aria-hidden="true" />
          <img data-part="logo" src={logos()[1]} alt="" width={local.size ?? 22} height={local.size ?? 22} />
        </Show>
      </Show>
    </span>
  );
}

export type CardImageProps = JSX.ImgHTMLAttributes<HTMLImageElement>;

export function CardImage(props: CardImageProps): JSX.Element {
  const card = useContext(CardContext);
  const node = <img alt="" {...props} {...domAttrs(cardPartAttrs("image"))} />;
  card?.images.add(node as object);
  return node;
}

export type CardFeatureProps = Omit<JSX.HTMLAttributes<HTMLDivElement>, "title" | "children"> & {
  icon?: JSX.Element;
  title?: string;
  description?: string;
};

export function CardFeature(props: CardFeatureProps): JSX.Element {
  const [local, rest] = splitProps(props, ["icon", "title", "description"]);
  // 节点类的 prop 每读一次就新建一份 DOM,先解析成一份。
  const icon = children(() => local.icon);
  return (
    <div {...rest} {...domAttrs(cardPartAttrs("feature"))}>
      <Show when={icon()}>
        <span data-part="feature-icon" aria-hidden="true">
          {icon()}
        </span>
      </Show>
      <span data-part="feature-text">
        <span data-part="feature-title">{local.title}</span>
        <span data-part="feature-description">{local.description}</span>
      </span>
    </div>
  );
}

export type CardButtonProps = Omit<JSX.ButtonHTMLAttributes<HTMLElement>, "ref"> &
  Omit<CardButtonOptions, "icon" | "disabled"> & {
    icon?: JSX.Element;
  };

export function CardButton(props: CardButtonProps): JSX.Element {
  const [local, rest] = splitProps(props, [
    "variant",
    "href",
    "external",
    "icon",
    "iconPosition",
    "disabled",
    "class",
    "children",
  ]);
  const icon = children(() => local.icon);
  const options = (): CardButtonOptions => ({
    variant: local.variant,
    href: local.href,
    external: local.external,
    icon: Boolean(icon()),
    iconPosition: local.iconPosition,
    disabled: local.disabled,
  });
  const state = createMemo(() => cardButtonState(options()));
  // 链接忽略 `disabled`,按下反馈也照常。
  const press = createBehavior(cardButtonBehavior, () => ({ disabled: state().tag === "button" && local.disabled }));
  const slot = () => (
    <span data-part="icon" aria-hidden="true">
      {icon()}
    </span>
  );

  return (
    <Dynamic
      // 断言只为类型,同上。
      component={state().tag as "button"}
      {...rest}
      {...domAttrs(cardButtonAttrs(options()))}
      {...state().native}
      class={cx("zx-card-button", local.class)}
      ref={press.ref}
    >
      <Show when={state().iconSide === "start"}>{slot()}</Show>
      <span data-part="label">{local.children}</span>
      <Show when={state().iconSide === "end"}>{slot()}</Show>
      <Show when={local.external}>
        <span data-part="external" aria-hidden="true">
          <Icon glyph={arrowRight} />
        </span>
      </Show>
    </Dynamic>
  );
}
