<script>
  import { Effect, Icon } from "@zerx-icons/svelte";
  import { Plus } from "@zerx-icons/svelte/badges";
  import { FileImage as ColorImage, Folder as ColorFolder } from "@zerx-icons/svelte/color";
  import { FileImage as DuotoneImage } from "@zerx-icons/svelte/duotone";
  import { DotSphere, SpectrumOrb } from "@zerx-icons/svelte/effects";
  import { Folder } from "@zerx-icons/svelte/line";
  import { FileImage as SolidImage } from "@zerx-icons/svelte/solid";
</script>

<Icon icon={Folder} size={16} />
<Icon icon={Folder} />
<Icon icon={Folder} strokeWidth={1.5} class="tint" />
<Icon icon={SolidImage} />
<Icon icon={DuotoneImage} />
<Icon icon={ColorImage} />
<Icon icon={ColorFolder} size={32} label="文件夹" />
<Icon icon={SolidImage} size={32} badge={Plus} badgeTone="color" />
<Effect effect={SpectrumOrb} label="思考中" />
<Effect effect={DotSphere} size={32} level={0.8} colors={["currentColor"]} />
