import { Card, CardButton, CardDescription, CardFooter, CardGroup, CardHeader, CardMedia, CardTitle } from "@zerx-ui/react";
import { features } from "./features.ts";
import logo from "./logo.svg";

const open = () => undefined;

export default function Outlined() {
  return (
    <div style={{ width: "100%", maxWidth: 520 }}>
      <CardGroup orientation="inline" border="outlined">
        {features.map(({ title, description }) => (
          <Card key={title} onClick={open}>
            <CardMedia logo={logo} />
            <CardHeader>
              <CardTitle>{title}</CardTitle>
              <CardDescription>{description}</CardDescription>
            </CardHeader>
            <CardFooter>
              <CardButton variant="primary" onClick={open}>
                Start
              </CardButton>
            </CardFooter>
          </Card>
        ))}
      </CardGroup>
    </div>
  );
}
