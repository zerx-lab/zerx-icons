import { View } from "nsh";
import { Button } from "zerx-ui-nsh";

const variants = [
  ["primary", "Primary"],
  ["secondary", "Secondary"],
  ["tertiary", "Tertiary"],
  ["ghost", "Ghost"],
  ["destructive", "Delete"],
] as const;

export default function Variants() {
  const buttons = () => variants.map(([variant, label]) => <Button variant={variant}>{label}</Button>);
  return (
    <View class="gap-8">
      <View class="flex-row gap-2">{buttons()}</View>
      <View class="gap-2">{buttons()}</View>
    </View>
  );
}
