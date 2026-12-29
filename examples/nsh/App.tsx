import { mount, Scroll, signal, Text, View } from "nsh";
import { Button } from "nsh/base";
import { Window } from "nsh/desktop";
import { Icon } from "nsh-icon";
import { Plus } from "zerx-icons-nsh/badges";
import { FileImage as ColorImage, FileLock as ColorLock, Folder as ColorFolder } from "zerx-icons-nsh/color";
import { FileImage as DuotoneImage, FileLock as DuotoneLock, Folder as DuotoneFolder } from "zerx-icons-nsh/duotone";
import {
  Bubble,
  GlassOrb,
  LiquidDots,
  MagmaOrb,
  Mercury,
  SilkOrb,
  SpectrumOrb,
  DitherOrb,
  DotMatrix,
  DotMorph,
  DotRing,
  DotSphere,
  DotVortex,
  OrbitDots,
  CometRing,
  GlowFrame,
  HaloRing,
  SpectrumWave,
} from "zerx-icons-nsh/effects";
import { FileImage, FileLock, Folder } from "zerx-icons-nsh/line";
import { EffectIcon, MotionIcon } from "zerx-icons-nsh/motion";
import * as color from "zerx-icons-nsh/motion/color";
import * as duotone from "zerx-icons-nsh/motion/duotone";
import * as line from "zerx-icons-nsh/motion/line";
import * as solid from "zerx-icons-nsh/motion/solid";
import { FileImage as SolidImage, FileLock as SolidLock, Folder as SolidFolder } from "zerx-icons-nsh/solid";

const STYLES = [
  { name: "line", icons: [Folder, FileImage, FileLock] },
  { name: "solid", icons: [SolidFolder, SolidImage, SolidLock] },
  { name: "duotone", icons: [DuotoneFolder, DuotoneImage, DuotoneLock] },
  { name: "color", icons: [ColorFolder, ColorImage, ColorLock] },
];
const SIZES = [16, 24, 48];

/** 每种风格各一个 hold、spin、nudge、draw。具名取用,打包时只带这几个。 */
const MOTIONS = [
  { style: "line", folder: line.Folder, icons: [{ name: "folder", icon: line.Folder }, { name: "file-disc", icon: line.FileDisc }, { name: "file-apk", icon: line.FileApk }, { name: "file-check", icon: line.FileCheck }] },
  { style: "solid", folder: solid.Folder, icons: [{ name: "folder", icon: solid.Folder }, { name: "file-disc", icon: solid.FileDisc }, { name: "file-apk", icon: solid.FileApk }, { name: "file-check", icon: solid.FileCheck }] },
  { style: "duotone", folder: duotone.Folder, icons: [{ name: "folder", icon: duotone.Folder }, { name: "file-disc", icon: duotone.FileDisc }, { name: "file-apk", icon: duotone.FileApk }, { name: "file-check", icon: duotone.FileCheck }] },
  { style: "color", folder: color.Folder, icons: [{ name: "folder", icon: color.Folder }, { name: "file-disc", icon: color.FileDisc }, { name: "file-apk", icon: color.FileApk }, { name: "file-check", icon: color.FileCheck }] },
];

const EFFECTS = [
  { name: "bubble", effect: Bubble },
  { name: "glass-orb", effect: GlassOrb },
  { name: "liquid-dots", effect: LiquidDots },
  { name: "magma-orb", effect: MagmaOrb },
  { name: "mercury", effect: Mercury },
  { name: "silk-orb", effect: SilkOrb },
  { name: "spectrum-orb", effect: SpectrumOrb },
  { name: "dither-orb", effect: DitherOrb },
  { name: "dot-matrix", effect: DotMatrix },
  { name: "dot-morph", effect: DotMorph },
  { name: "dot-ring", effect: DotRing },
  { name: "dot-sphere", effect: DotSphere },
  { name: "dot-vortex", effect: DotVortex },
  { name: "orbit-dots", effect: OrbitDots },
  { name: "comet-ring", effect: CometRing },
  { name: "glow-frame", effect: GlowFrame },
  { name: "halo-ring", effect: HaloRing },
  { name: "spectrum-wave", effect: SpectrumWave },
];

function Effects() {
  return (
    <View class="flex-row flex-wrap gap-4 p-6">
      <Each of={EFFECTS}>
        {(item) => (
          <View class="w-24 items-center gap-2">
            <EffectIcon effect={item().effect} size={72} label={item().name} />
            <EffectIcon effect={item().effect} size={24} />
            <Text class="text-xs text-muted-foreground">{item().name}</Text>
          </View>
        )}
      </Each>
    </View>
  );
}

function Samples(props: { label: string }) {
  return (
    <View class="gap-4 p-6">
      <Each of={STYLES}>
        {(style) => (
          <View class="flex-row items-center gap-4">
            <Text class="w-20 text-sm text-muted-foreground">{style().name}</Text>
            <Each of={SIZES}>
              {(size) => (
                <View class="flex-row items-center gap-3">
                  <Each of={style().icons}>
                    {(icon) => <Icon icon={icon()} size={size()} class="text-foreground" />}
                  </Each>
                </View>
              )}
            </Each>
          </View>
        )}
      </Each>
      <Icon icon={Folder} size={24} strokeWidth={1.5} label={props.label} class="text-primary" />
    </View>
  );
}

function Motions() {
  // 打开后由按钮决定悬停状态;关闭时各图标跟随鼠标。
  const playing = signal(false);
  return (
    <View class="gap-4 p-6">
      <Button onPress={() => playing.update((on) => !on)} class="self-start rounded-md bg-primary px-3 py-1.5">
        <Text class="text-sm text-primary-foreground">{playing() ? "停止" : "全部播放"}</Text>
      </Button>
      <Each of={MOTIONS}>
        {(row) => (
          <View class="flex-row items-center gap-3">
            <Text class="w-16 text-sm text-muted-foreground">{row().style}</Text>
            <Each of={row().icons}>
              {(item) => (
                <MotionIcon
                  icon={item().icon}
                  size={40}
                  hover={playing() || null}
                  label={`${row().style} ${item().name}`}
                  class="text-foreground"
                />
              )}
            </Each>
            <MotionIcon
              icon={row().folder}
              badge={Plus}
              size={40}
              hover={playing() || null}
              label={`${row().style} folder plus`}
              class="text-foreground"
            />
          </View>
        )}
      </Each>
    </View>
  );
}

mount(() => (
  <Window id="main" title="Zerx Icons">
    {() => (
      <Scroll class="flex-1 bg-background">
        <Effects />
        <Motions />
        <Samples label="Folder" />
      </Scroll>
    )}
  </Window>
));
