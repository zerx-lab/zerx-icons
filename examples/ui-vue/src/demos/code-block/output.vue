<script setup lang="ts">
import { CodeBlock } from "@zerx-ui/vue";

const log = `$ bun run build
[1/4] Reading tokens from tokens/tokens.json
[2/4] Writing packages/ui-core/src/tokens.css and packages/ui-core/src/tokens.ts
[3/4] Compiling 312 icons in four styles
warning: icons/sparkles/filled.svg has a node outside the 24 grid and was snapped to the nearest whole unit
[4/4] Bundling packages
  core      48.2 kB
  react     21.7 kB
Done in 3.4s`;
</script>

<template>
  <div style="width: 100%; max-width: 480px">
    <CodeBlock :code="log" wrap :max-height="160" hide-header />
  </div>
</template>
