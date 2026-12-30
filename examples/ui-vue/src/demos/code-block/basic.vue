<script setup lang="ts">
import { CodeBlock } from "@zerx-ui/vue";

const code = `export function Greeting({ name }: { name: string }) {
  return <p className="greeting">Hello, {name}!</p>;
}`;
</script>

<template>
  <div style="display: flex; flex-direction: column; gap: 12px; width: 100%; max-width: 480px">
    <CodeBlock :code="code" language="tsx" />
    <CodeBlock :code="code" language="tsx" title="greeting.tsx" line-numbers />
  </div>
</template>
