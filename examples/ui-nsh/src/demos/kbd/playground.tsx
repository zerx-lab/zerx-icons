import { View } from "nsh";
import { Button, KbdGroup } from "zerx-ui-nsh";

interface Props {
  keys?: string;
  tone?: "default" | "inverted";
}

export default function Playground(props: Props) {
  const caps = () => <KbdGroup keys={props.keys ?? "mod+shift+p"} tone={props.tone ?? "default"} />;
  // inverted 键帽要放在深色表面上才看得见:用 primary 按钮当底。
  return (
    <View class="p-3">{props.tone === "inverted" ? <Button label="Shortcut">{caps()}</Button> : caps()}</View>
  );
}
