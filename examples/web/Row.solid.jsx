import { Plus } from "@zerx-icons/solid/badges";
import { FileImage as ColorImage, Folder as ColorFolder } from "@zerx-icons/solid/color";
import { FileImage as DuotoneImage } from "@zerx-icons/solid/duotone";
import { DotSphere, SpectrumOrb } from "@zerx-icons/solid/effects";
import { Folder } from "@zerx-icons/solid/line";
import { FileImage as SolidImage } from "@zerx-icons/solid/solid";

export default function Row() {
  return (
    <>
      <Folder size={16} />
      <Folder />
      <Folder strokeWidth={1.5} class="tint" />
      <SolidImage />
      <DuotoneImage />
      <ColorImage />
      <ColorFolder size={32} label="文件夹" />
      <SolidImage size={32} badge={Plus} badgeTone="color" />
      <SpectrumOrb label="思考中" />
      <DotSphere size={32} level={0.8} colors={["currentColor"]} />
    </>
  );
}
