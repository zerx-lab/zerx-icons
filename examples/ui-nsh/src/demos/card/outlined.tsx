import { View } from "nsh";
import { Card, CardButton, CardDescription, CardFooter, CardGroup, CardHeader, CardMedia, CardTitle } from "zerx-ui-nsh";
import { features } from "./features";
import logo from "./logo.svg";

const open = () => undefined;

export default function Outlined() {
  return (
    <View class="w-[520px] max-w-full">
      <CardGroup orientation="inline" border="outlined">
        {features.map(({ title, description }) => (
          <Card onClick={open}>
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
    </View>
  );
}
