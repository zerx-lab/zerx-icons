import "@zerx-ui/core/styles/base.css";
import "@zerx-ui/core/styles/card.css";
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
  Children,
  createContext,
  isValidElement,
  useContext,
  useId,
  type ComponentPropsWithRef,
  type ElementType,
  type MouseEventHandler,
  type ReactNode,
} from "react";
import { reactProps, useBehavior, useMergedRefs } from "./adapter.ts";
import { Icon } from "./icon.tsx";

export type { CardButtonVariant, CardOrientation } from "@zerx-ui/core/card";

const CardGroupContext = createContext<CardGroupOptions | null>(null);
/** 卡片标题的 id,覆盖元素用它做可访问名称。 */
const CardContext = createContext<string | undefined>(undefined);

export type CardGroupProps = ComponentPropsWithRef<"div"> & CardGroupOptions;

export function CardGroup({
  orientation = "card",
  columns = 1,
  border = "none",
  separated = false,
  fluidHover = true,
  className,
  style,
  children,
  ref,
  ...props
}: CardGroupProps): ReactNode {
  const options: CardGroupOptions = { orientation, columns, border, separated, fluidHover };
  const attrs = reactProps(cardGroupAttrs(options));
  const [behaviorRef] = useBehavior(cardGroupBehavior, { fluidHover, columns, separated });
  const rootRef = useMergedRefs<HTMLDivElement>(behaviorRef, ref);

  return (
    <div {...props} {...attrs} className={cx(attrs.className, className)} style={{ ...cardGroupStyle(options), ...style }} ref={rootRef}>
      {fluidHover && <div data-part="highlight" aria-hidden="true" />}
      <CardGroupContext value={options}>{children}</CardGroupContext>
    </div>
  );
}

export interface CardProps
  extends Omit<ComponentPropsWithRef<"div">, "onClick">,
    Omit<CardOptions, "clickable" | "image"> {
  /** 让整张卡片成为按钮;有 `href` 时挂在链接上。 */
  onClick?: MouseEventHandler<HTMLElement>;
  /** 按下关闭按钮时调用,移除卡片由调用方完成。 */
  onDismiss?: () => void;
}

export function Card({
  onClick,
  onDismiss,
  href,
  external,
  label,
  selected,
  disabled,
  dismissible,
  dismissOnHover,
  size,
  className,
  children,
  ...props
}: CardProps): ReactNode {
  const group = useContext(CardGroupContext);
  const titleId = useId();
  const parts = Children.toArray(children);
  const image = parts.find((part) => isValidElement(part) && part.type === CardImage);
  const options: CardOptions = {
    href,
    external,
    clickable: Boolean(onClick),
    label,
    selected,
    disabled,
    dismissible,
    dismissOnHover,
    size,
    image: image !== undefined,
  };
  const state = cardState(options, group);
  const attrs = reactProps(cardAttrs(options, group));
  const Overlay: ElementType | null = state.overlay;

  return (
    <div {...props} {...attrs} className={cx(attrs.className, className)}>
      {selected && <span {...reactProps(cardPartAttrs("fill"))} aria-hidden="true" />}
      {Overlay && <Overlay {...reactProps(cardOverlayAttrs(options, titleId))} {...state.native} onClick={onClick} />}
      <CardContext value={titleId}>
        {image !== undefined && state.orientation === "inline" ? (
          <>
            {image}
            <div {...reactProps(cardPartAttrs("column"))}>{parts.filter((part) => part !== image)}</div>
          </>
        ) : (
          children
        )}
      </CardContext>
      {dismissible && (
        <button {...reactProps(cardDismissAttrs())} onClick={onDismiss}>
          <Icon glyph={close} />
        </button>
      )}
    </div>
  );
}

export type CardSectionProps = ComponentPropsWithRef<"div">;

function Section({ part, className, ...props }: CardSectionProps & { part: CardPart }): ReactNode {
  return <div {...props} {...reactProps(cardPartAttrs(part))} className={className} />;
}

export function CardHeader(props: CardSectionProps): ReactNode {
  return <Section {...props} part="header" />;
}

export function CardContent(props: CardSectionProps): ReactNode {
  return <Section {...props} part="content" />;
}

export function CardFooter(props: CardSectionProps): ReactNode {
  return <Section {...props} part="footer" />;
}

export function CardAction(props: CardSectionProps): ReactNode {
  return <Section {...props} part="action" />;
}

export function CardDescription(props: CardSectionProps): ReactNode {
  return <Section {...props} part="description" />;
}

export function CardTitle({ children, ...props }: CardSectionProps): ReactNode {
  const id = useContext(CardContext);
  return (
    <Section id={id} {...props} part="title">
      <span data-part="title-sizer" aria-hidden="true">
        {children}
      </span>
      <span data-part="title-text">{children}</span>
    </Section>
  );
}

export interface CardMediaProps extends Omit<ComponentPropsWithRef<"span">, "children"> {
  /** 放在浅色方块里的图标;传了 `logo` 时忽略。 */
  icon?: ReactNode;
  /** 图片地址;两个时显示为连线的一对。 */
  logo?: string | readonly [string, string];
  logoAlt?: string;
  /** logo 边长,默认 22。 */
  size?: number;
  /** 图标方块用强调色,仅在卡片没有悬停底色时生效。 */
  accent?: boolean;
}

export function CardMedia({
  icon,
  logo,
  logoAlt = "",
  size = 22,
  accent,
  className,
  ...props
}: CardMediaProps): ReactNode {
  const [first, second] = cardLogos(logo);
  return (
    <span {...props} {...reactProps(cardMediaAttrs({ logo: first !== undefined, accent }))} className={className}>
      {first === undefined ? (
        icon
      ) : (
        <>
          <img data-part="logo" src={first} alt={logoAlt} width={size} height={size} />
          {second !== undefined && (
            <>
              <span data-part="link" aria-hidden="true" />
              <img data-part="logo" src={second} alt="" width={size} height={size} />
            </>
          )}
        </>
      )}
    </span>
  );
}

export type CardImageProps = ComponentPropsWithRef<"img">;

export function CardImage({ alt = "", className, ...props }: CardImageProps): ReactNode {
  return <img {...props} alt={alt} {...reactProps(cardPartAttrs("image"))} className={className} />;
}

export interface CardFeatureProps extends Omit<ComponentPropsWithRef<"div">, "title" | "children"> {
  icon?: ReactNode;
  title?: string;
  description?: string;
}

export function CardFeature({ icon, title, description, className, ...props }: CardFeatureProps): ReactNode {
  return (
    <div {...props} {...reactProps(cardPartAttrs("feature"))} className={className}>
      {icon && (
        <span data-part="feature-icon" aria-hidden="true">
          {icon}
        </span>
      )}
      <span data-part="feature-text">
        <span data-part="feature-title">{title}</span>
        <span data-part="feature-description">{description}</span>
      </span>
    </div>
  );
}

export interface CardButtonProps
  extends Omit<ComponentPropsWithRef<"button">, "ref">,
    Omit<CardButtonOptions, "icon" | "disabled"> {
  icon?: ReactNode;
}

export function CardButton({
  variant,
  href,
  external,
  icon,
  iconPosition,
  disabled,
  className,
  children,
  ...props
}: CardButtonProps): ReactNode {
  const options: CardButtonOptions = { variant, href, external, icon: Boolean(icon), iconPosition, disabled };
  const state = cardButtonState(options);
  const attrs = reactProps(cardButtonAttrs(options));
  // 链接忽略 `disabled`,按下反馈也照常。
  const [pressRef] = useBehavior(cardButtonBehavior, { disabled: state.tag === "button" && disabled });
  // 写成类型标注会被收窄回 `"button" | "a"`,两种元素的属性类型对不上。
  const Tag = state.tag as ElementType;
  const slot = state.iconSide && (
    <span data-part="icon" aria-hidden="true">
      {icon}
    </span>
  );

  return (
    <Tag {...props} {...attrs} {...state.native} className={cx(attrs.className, className)} ref={pressRef}>
      {state.iconSide === "start" && slot}
      <span data-part="label">{children}</span>
      {state.iconSide === "end" && slot}
      {external && (
        <span data-part="external" aria-hidden="true">
          <Icon glyph={arrowRight} />
        </span>
      )}
    </Tag>
  );
}
