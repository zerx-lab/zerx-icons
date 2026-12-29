<script setup>
import { FileImage as ColorImage, Folder as ColorFolder } from "@zerx-icons/vue/color";
import { FileImage as DuotoneImage } from "@zerx-icons/vue/duotone";
import { Folder } from "@zerx-icons/vue/line";
import { FileImage as SolidImage } from "@zerx-icons/vue/solid";
</script>

<template>
  <Folder :size="16" />
  <Folder />
  <Folder :stroke-width="1.5" class="tint" />
  <SolidImage />
  <DuotoneImage />
  <ColorImage />
  <ColorFolder :size="32" label="文件夹" />
</template>
