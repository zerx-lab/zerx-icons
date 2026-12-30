import { Card, CardButton, CardDescription, CardFooter, CardGroup, CardHeader, CardMedia, CardTitle } from "@zerx-ui/react";
import { Icon } from "@zerx-ui/react/icon";
import { features } from "./features.ts";

const open = () => undefined;

export default function Basic() {
  return (
    <div style={{ width: "100%", maxWidth: 520 }}>
      <CardGroup orientation="inline">
        {features.map(({ title, description, icon }) => (
          <Card key={title} onClick={open}>
            <CardMedia icon={<Icon glyph={icon} />} />
            <CardHeader>
              <CardTitle>{title}</CardTitle>
              <CardDescription>{description}</CardDescription>
            </CardHeader>
            <CardFooter>
              <CardButton onClick={open}>Open</CardButton>
            </CardFooter>
          </Card>
        ))}
      </CardGroup>
    </div>
  );
}
