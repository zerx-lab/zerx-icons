<script>
  import { Icon } from "@zerx-icons/svelte";
  import { FileImage as ColorImage, Folder as ColorFolder } from "@zerx-icons/svelte/color";
  import { FileImage as DuotoneImage } from "@zerx-icons/svelte/duotone";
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
