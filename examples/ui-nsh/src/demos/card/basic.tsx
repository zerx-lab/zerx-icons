import { View } from "nsh";
import { Card, CardButton, CardDescription, CardFooter, CardGroup, CardHeader, CardMedia, CardTitle, Icon } from "zerx-ui-nsh";
import { features } from "./features";

const open = () => undefined;

export default function Basic() {
  return (
    <View class="w-[520px] max-w-full">
      <CardGroup orientation="inline">
        {features.map(({ title, description, icon }) => (
          <Card onClick={open}>
            <CardMedia icon={<Icon d={icon} />} />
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
    </View>
  );
}
