import { Card, CardButton, CardContent, CardFeature, CardFooter, CardHeader, CardImage, CardTitle } from "@zerx-ui/react";
import { Icon } from "@zerx-ui/react/icon";
import { useState } from "react";
import art from "./art.svg";
import { brush, grid } from "./features.ts";

const open = () => undefined;

export default function Promo() {
  const [visible, setVisible] = useState(true);

  if (!visible)
    return (
      <CardButton variant="link" style={{ textDecorationLine: "underline" }} onClick={() => setVisible(true)}>
        Restore card
      </CardButton>
    );

  return (
    <div style={{ width: "100%", maxWidth: 300 }}>
      <Card
        dismissible
        onDismiss={() => setVisible(false)}
        style={{ border: "1px solid color-mix(in oklab, var(--zx-border) 60%, transparent)" }}
      >
        <CardImage src={art} />
        <CardHeader>
          <CardTitle>Try the new Card</CardTitle>
        </CardHeader>
        <CardContent>
          <CardFeature
            icon={<Icon glyph={brush} />}
            title="Sharp at any size"
            description="Built from tokens, so light, dark and every radius match"
          />
          <CardFeature
            icon={<Icon glyph={grid} />}
            title="Three layouts"
            description="Stacked, inline or grid from one set of parts"
          />
        </CardContent>
        <CardFooter>
          <CardButton variant="primary" onClick={open}>
            Start
          </CardButton>
          <CardButton onClick={open}>Details</CardButton>
        </CardFooter>
      </Card>
    </div>
  );
}
