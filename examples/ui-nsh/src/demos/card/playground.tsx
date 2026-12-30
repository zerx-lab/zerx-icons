import { computed, signal, View } from "nsh";
import {
  Card,
  CardButton,
  CardDescription,
  CardFooter,
  CardGroup,
  CardHeader,
  CardImage,
  CardMedia,
  CardTitle,
  Icon,
  type CardButtonVariant,
  type CardOrientation,
} from "zerx-ui-nsh";
import art from "./art.svg";
import { features } from "./features";
import logo from "./logo.svg";

interface Props {
  media?: "icon" | "logo" | "image" | "none";
  description?: boolean;
  primaryButton?: boolean;
  secondaryButton?: boolean;
  ghostButton?: boolean;
  orientation?: CardOrientation;
  columns?: "1" | "2" | "3";
  border?: "none" | "outlined";
  separated?: boolean;
  fluidHover?: boolean;
  coloredIcon?: boolean;
  selected?: boolean;
}

const open = () => undefined;

export default function Playground(props: Props) {
  const chosen = signal([1]);
  const media = () => props.media ?? "icon";
  const inline = () => props.orientation === "inline";
  const indexes = computed(() => Array.from({ length: props.columns === "3" ? 6 : 4 }, (_, index) => index));
  const buttons = computed(() => {
    const list: { variant: CardButtonVariant; label: string }[] = [];
    if (props.primaryButton) list.push({ variant: "primary", label: "Start" });
    if (props.secondaryButton) list.push({ variant: "secondary", label: "Details" });
    if (props.ghostButton) list.push({ variant: "ghost", label: "Open" });
    // 横向且无图时按钮在行尾:primary 贴末端。
    if (inline() && media() !== "image") list.reverse();
    return list;
  });

  const card = (index: number) => {
    const feature = features[index % features.length]!;
    const mediaPart = () => (
      <>
        <If when={media() === "icon"}>
          <CardMedia icon={<Icon d={feature.icon} />} accent={(props.coloredIcon ?? false) && !(props.fluidHover ?? true)} />
        </If>
        <If when={media() === "logo"}>
          <CardMedia logo={logo} size={32} />
        </If>
      </>
    );
    return (
      <Card
        selected={(props.selected ?? false) && chosen().includes(index)}
        onClick={() => {
          if (props.selected)
            chosen.update((list) => (list.includes(index) ? list.filter((at) => at !== index) : [...list, index]));
        }}
      >
        <If when={media() === "image"}>
          <CardImage src={art} />
        </If>
        <If when={inline()}>{mediaPart()}</If>
        <CardHeader>
          <If when={!inline()}>{mediaPart()}</If>
          <CardTitle>{feature.title}</CardTitle>
          <If when={props.description ?? true}>
            <CardDescription>{feature.description}</CardDescription>
          </If>
        </CardHeader>
        <If when={buttons().length > 0}>
          <CardFooter>
            <Each of={buttons()}>
              {(button) => (
                <CardButton variant={button().variant} onClick={open}>
                  {button().label}
                </CardButton>
              )}
            </Each>
          </CardFooter>
        </If>
      </Card>
    );
  };

  return (
    <View class="w-[560px] max-w-full">
      <CardGroup
        orientation={props.orientation ?? "card"}
        columns={inline() ? 1 : Number(props.columns ?? "2")}
        border={props.border ?? "none"}
        separated={(props.separated ?? false) || media() === "image"}
        fluidHover={props.fluidHover ?? true}
      >
        <Each of={indexes()}>{(index) => card(index())}</Each>
      </CardGroup>
    </View>
  );
}
