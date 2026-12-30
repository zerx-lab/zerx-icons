<script lang="ts">
  import {
    confirmationAnnounceAttrs,
    confirmationAttrs,
    confirmationResultAttrs,
    confirmationResultBehavior,
  } from "@zerx-ui/core/banner";
  import { check, close } from "@zerx-ui/core/glyphs";
  import { untrack } from "svelte";
  import { behavior } from "./adapter.svelte";
  import type { ConfirmationProps } from "./banner";
  import BannerAction from "./BannerAction.svelte";
  import BannerActions from "./BannerActions.svelte";
  import BannerFrame from "./BannerFrame.svelte";
  import BannerTitle from "./BannerTitle.svelte";
  import Icon from "./Icon.svelte";

  let {
    title,
    description,
    // 叫 `state` 的局部变量会和 `$state` 冲突。
    state: stage = "requested",
    onApprove,
    onDeny,
    approveLabel = "Approve",
    denyLabel = "Deny",
    approvedLabel = "Approved",
    deniedLabel = "Denied",
    ref = $bindable(),
    ...rest
  }: ConfirmationProps = $props();

  const uid = $props.id();
  const ids = { title: `zx-${uid}-title`, description: `zx-${uid}-description` };
  // 只有亲眼见过提问的结果才播进场;一挂上就已回答的直接显示。
  let asked = $state(untrack(() => stage === "requested"));
  $effect.pre(() => {
    if (stage === "requested") asked = true;
  });
  const answer = $derived(stage === "requested" ? "" : stage === "approved" ? approvedLabel : deniedLabel);
  const result = behavior(confirmationResultBehavior, () => ({ appear: asked }));
</script>

<BannerFrame bind:ref {...rest} open surface={confirmationAttrs(ids, !!description)}>
  <BannerTitle id={ids.title}>
    {#if typeof title === "string"}{title}{:else}{@render title()}{/if}
  </BannerTitle>
  {#if description}
    <div data-part="description" id={ids.description}>
      {#if typeof description === "string"}{description}{:else}{@render description()}{/if}
    </div>
  {/if}
  <BannerActions>
    {#if stage === "requested"}
      <BannerAction variant="primary" onClick={onApprove}>{approveLabel}</BannerAction>
      <BannerAction variant="ghost" onClick={onDeny}>{denyLabel}</BannerAction>
    {:else}
      <div {...confirmationResultAttrs()} {@attach result}>
        <Icon glyph={stage === "approved" ? check : close} />
        <span>{answer}</span>
      </div>
    {/if}
  </BannerActions>
  <span {...confirmationAnnounceAttrs()}>{answer}</span>
</BannerFrame>
