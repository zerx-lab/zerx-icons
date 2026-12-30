import type { Glyph } from "@zerx-ui/core/glyphs";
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
  type CardButtonVariant,
  type CardOrientation,
} from "@zerx-ui/solid";
import { createMemo, createSignal, For, mergeProps, Show } from "solid-js";
import art from "./art.svg";
import { features } from "./features.ts";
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

function Icon(props: { glyph: Glyph }) {
  return (
    <svg viewBox={props.glyph.viewBox} fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
      <For each={props.glyph.paths}>{(d) => <path d={d} />}</For>
    </svg>
  );
}

const open = () => undefined;

export default function Playground(input: Props) {
  const props = mergeProps(
    {
      media: "icon" as const,
      description: true,
      primaryButton: false,
      secondaryButton: false,
      ghostButton: false,
      orientation: "card" as const,
      columns: "2" as const,
      border: "none" as const,
      separated: false,
      fluidHover: true,
      coloredIcon: false,
      selected: false,
    },
    input,
  );
  const [chosen, setChosen] = createSignal<readonly number[]>([1]);
  const inline = () => props.orientation === "inline";
  const cards = createMemo(() => Array.from({ length: props.columns === "3" ? 6 : 4 }, (_, index) => index));

  const buttons = createMemo(() => {
    const list: (readonly [CardButtonVariant, string])[] = [];
    if (props.primaryButton) list.push(["primary", "Start"]);
    if (props.secondaryButton) list.push(["secondary", "Details"]);
    if (props.ghostButton) list.push(["ghost", "Open"]);
    // 横向且无图时按钮在行尾:primary 贴末端。
    if (inline() && props.media !== "image") list.reverse();
    return list;
  });

  return (
    <div style={{ width: "100%", "max-width": "560px" }}>
      <CardGroup
        orientation={props.orientation}
        columns={inline() ? 1 : Number(props.columns)}
        border={props.border}
        separated={props.separated || props.media === "image"}
        fluidHover={props.fluidHover}
      >
        <For each={cards()}>
          {(index) => {
            const feature = features[index % features.length]!;
            const mediaPart = () =>
              props.media === "icon" ? (
                <CardMedia icon={<Icon glyph={feature.icon} />} accent={props.coloredIcon && !props.fluidHover} />
              ) : props.media === "logo" ? (
                <CardMedia logo={logo} size={32} />
              ) : null;
            return (
              <Card
                selected={props.selected && chosen().includes(index)}
                onClick={() => {
                  if (props.selected)
                    setChosen((previous) =>
                      previous.includes(index) ? previous.filter((at) => at !== index) : [...previous, index],
                    );
                }}
              >
                <Show when={props.media === "image"}>
                  <CardImage src={art} />
                </Show>
                <Show when={inline()}>{mediaPart()}</Show>
                <CardHeader>
                  <Show when={!inline()}>{mediaPart()}</Show>
                  <CardTitle>{feature.title}</CardTitle>
                  <Show when={props.description}>
                    <CardDescription>{feature.description}</CardDescription>
                  </Show>
                </CardHeader>
                <Show when={buttons().length > 0}>
                  <CardFooter>
                    <For each={buttons()}>
                      {([variant, label]) => (
                        <CardButton variant={variant} onClick={open}>
                          {label}
                        </CardButton>
                      )}
                    </For>
                  </CardFooter>
                </Show>
              </Card>
            );
          }}
        </For>
      </CardGroup>
    </div>
  );
}
