import {
  Banner,
  BannerAction,
  BannerActions,
  BannerDescription,
  BannerTitle,
  Button,
  type BannerContrast,
  type BannerStatus,
  type BannerVariant,
} from "@zerx-ui/solid";
import { createSignal, mergeProps, onCleanup, Show } from "solid-js";
import { Bars, Page } from "./page.tsx";

const copy: Record<BannerStatus, { title: string; description: string; actions: readonly [string, string, string] }> = {
  default: {
    title: "A new version is ready",
    description: "Restart the app to finish updating.",
    actions: ["Restart", "Release notes", "Later"],
  },
  info: {
    title: "New components are available",
    description: "Run the install command again to get the latest versions.",
    actions: ["Copy command", "Changes", "Later"],
  },
  success: {
    title: "Your changes are live",
    description: "The site was published two minutes ago.",
    actions: ["View site", "Share", "Undo"],
  },
  warning: {
    title: "Scheduled maintenance tonight at 22:00 UTC",
    description: "The API will be read only for about fifteen minutes.",
    actions: ["Review plan", "Status page", "Remind me"],
  },
  error: {
    title: "The build failed",
    description: "Type errors in two files stopped the deploy.",
    actions: ["View logs", "Retry", "Ignore"],
  },
};

interface Props {
  variant?: BannerVariant;
  status?: BannerStatus;
  contrast?: BannerContrast;
  description?: boolean;
  primaryAction?: boolean;
  secondaryAction?: boolean;
  ghostAction?: boolean;
  dismissible?: boolean;
}

/** 记住出现过的最大高度:横幅关掉后页面不缩。 */
function holdHeight(node: HTMLDivElement) {
  let tallest = 0;
  const observer = new ResizeObserver(() => {
    if (node.offsetHeight <= tallest) return;
    tallest = node.offsetHeight;
    node.style.minHeight = `${tallest}px`;
  });
  observer.observe(node);
  onCleanup(() => observer.disconnect());
}

export default function Playground(input: Props) {
  const props = mergeProps(
    {
      variant: "inline" as const,
      status: "success" as const,
      contrast: "low" as const,
      description: true,
      primaryAction: true,
      secondaryAction: true,
      ghostAction: false,
      dismissible: true,
    },
    input,
  );
  const [open, setOpen] = createSignal(true);
  const text = () => copy[props.status];

  const banner = () => (
    <Banner
      variant={props.variant}
      status={props.status}
      contrast={props.contrast}
      dismissible={props.dismissible}
      open={open()}
      onOpenChange={setOpen}
    >
      <BannerTitle>{text().title}</BannerTitle>
      <Show when={props.description}>
        <BannerDescription>{text().description}</BannerDescription>
      </Show>
      <Show when={props.primaryAction || props.secondaryAction || props.ghostAction}>
        <BannerActions>
          <Show when={props.primaryAction}>
            <BannerAction variant="primary">{text().actions[0]}</BannerAction>
          </Show>
          <Show when={props.secondaryAction}>
            <BannerAction>{text().actions[1]}</BannerAction>
          </Show>
          <Show when={props.ghostAction}>
            <BannerAction variant="ghost">{text().actions[2]}</BannerAction>
          </Show>
        </BannerActions>
      </Show>
    </Banner>
  );
  const show = () => (
    <Button
      variant="ghost"
      size="compact"
      style={{ visibility: open() ? "hidden" : "visible", "align-self": "center" }}
      onClick={() => setOpen(true)}
    >
      Show banner
    </Button>
  );

  return (
    <Show
      when={props.variant === "fixed"}
      fallback={
        <div
          ref={holdHeight}
          style={{ display: "flex", "flex-direction": "column", gap: "12px", width: "100%", "max-width": "560px" }}
        >
          <Bars count={2} />
          {banner()}
          <Bars count={2} />
          {show()}
        </div>
      }
    >
      <Page height={280} action={show()} banner={banner()} />
    </Show>
  );
}
