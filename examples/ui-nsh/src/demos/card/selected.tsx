import { signal, View } from "nsh";
import { Card, CardDescription, CardGroup, CardHeader, CardMedia, CardTitle, Icon } from "zerx-ui-nsh";
import { features } from "./features";

export default function Selected() {
  const selected = signal(1);

  return (
    <View class="w-[520px] max-w-full">
      <CardGroup orientation="inline">
        {features.map(({ title, description, icon }, index) => (
          <Card label={title} selected={index === selected()} onClick={() => selected.set(index)}>
            <CardMedia icon={<Icon d={icon} />} />
            <CardHeader>
              <CardTitle>{title}</CardTitle>
              <CardDescription>{description}</CardDescription>
            </CardHeader>
          </Card>
        ))}
      </CardGroup>
    </View>
  );
}
