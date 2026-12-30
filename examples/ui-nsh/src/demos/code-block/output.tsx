import { View } from "nsh";
import { CodeBlock } from "zerx-ui-nsh";

const log = `$ bun run build
[1/4] Reading tokens from tokens/tokens.json
[2/4] Writing packages/ui-core/src/tokens.css and packages/ui-core/src/tokens.ts
[3/4] Compiling 312 icons in four styles
warning: icons/sparkles/filled.svg has a node outside the 24 grid and was snapped to the nearest whole unit
[4/4] Bundling packages
  core      48.2 kB
  react     21.7 kB
Done in 3.4s`;

export default function Output() {
  return (
    <View class="w-120 max-w-full">
      <CodeBlock code={log} wrap maxHeight={160} hideHeader />
    </View>
  );
}
