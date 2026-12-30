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
} from "@zerx-ui/react";
import { Icon } from "@zerx-ui/react/icon";
import { useState } from "react";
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

const open = () => undefined;

export default function Playground({
  media = "icon",
  description = true,
  primaryButton = false,
  secondaryButton = false,
  ghostButton = false,
  orientation = "card",
  columns = "2",
  border = "none",
  separated = false,
  fluidHover = true,
  coloredIcon = false,
  selected = false,
}: Props) {
  const [chosen, setChosen] = useState<readonly number[]>([1]);
  const inline = orientation === "inline";
  const count = columns === "3" ? 6 : 4;

  const buttons: (readonly [CardButtonVariant, string])[] = [];
  if (primaryButton) buttons.push(["primary", "Start"]);
  if (secondaryButton) buttons.push(["secondary", "Details"]);
  if (ghostButton) buttons.push(["ghost", "Open"]);
  // 横向且无图时按钮在行尾:primary 贴末端。
  if (inline && media !== "image") buttons.reverse();

  return (
    <div style={{ width: "100%", maxWidth: 560 }}>
      <CardGroup
        orientation={orientation}
        columns={inline ? 1 : Number(columns)}
        border={border}
        separated={separated || media === "image"}
        fluidHover={fluidHover}
      >
        {Array.from({ length: count }, (_, index) => {
          const feature = features[index % features.length]!;
          const accent = coloredIcon && !fluidHover;
          const mediaPart =
            media === "icon" ? (
              <CardMedia icon={<Icon glyph={feature.icon} />} accent={accent} />
            ) : media === "logo" ? (
              <CardMedia logo={logo} size={32} />
            ) : null;
          return (
            <Card
              key={index}
              selected={selected && chosen.includes(index)}
              onClick={() => {
                if (selected)
                  setChosen((previous) =>
                    previous.includes(index) ? previous.filter((at) => at !== index) : [...previous, index],
                  );
              }}
            >
              {media === "image" && <CardImage src={art} />}
              {inline && mediaPart}
              <CardHeader>
                {!inline && mediaPart}
                <CardTitle>{feature.title}</CardTitle>
                {description && <CardDescription>{feature.description}</CardDescription>}
              </CardHeader>
              {buttons.length > 0 && (
                <CardFooter>
                  {buttons.map(([variant, label]) => (
                    <CardButton key={variant} variant={variant} onClick={open}>
                      {label}
                    </CardButton>
                  ))}
                </CardFooter>
              )}
            </Card>
          );
        })}
      </CardGroup>
    </div>
  );
}
