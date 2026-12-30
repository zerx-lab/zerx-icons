import { Card, CardDescription, CardGroup, CardHeader, CardMedia, CardTitle } from "@zerx-ui/react";
import { Icon } from "@zerx-ui/react/icon";
import { useState } from "react";
import { features } from "./features.ts";

export default function Selected() {
  const [selected, setSelected] = useState(1);

  return (
    <div style={{ width: "100%", maxWidth: 520 }}>
      <CardGroup orientation="inline">
        {features.map(({ title, description, icon }, index) => (
          <Card key={title} label={title} selected={index === selected} onClick={() => setSelected(index)}>
            <CardMedia icon={<Icon glyph={icon} />} />
            <CardHeader>
              <CardTitle>{title}</CardTitle>
              <CardDescription>{description}</CardDescription>
            </CardHeader>
          </Card>
        ))}
      </CardGroup>
    </div>
  );
}
