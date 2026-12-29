<script setup>
import { Plus } from "@zerx-icons/vue/badges";
import { FileImage as ColorImage, Folder as ColorFolder } from "@zerx-icons/vue/color";
import { FileImage as DuotoneImage } from "@zerx-icons/vue/duotone";
import { DotSphere, SpectrumOrb } from "@zerx-icons/vue/effects";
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
  <SolidImage :size="32" :badge="Plus" badge-tone="color" />
  <SpectrumOrb label="思考中" />
  <DotSphere :size="32" :level="0.8" :colors="['currentColor']" />
</template>
