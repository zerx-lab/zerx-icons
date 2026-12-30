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
} from "@zerx-ui/react";
import { useState } from "react";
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
  return () => observer.disconnect();
}

export default function Playground({
  variant = "inline",
  status = "success",
  contrast = "low",
  description = true,
  primaryAction = true,
  secondaryAction = true,
  ghostAction = false,
  dismissible = true,
}: Props) {
  const [open, setOpen] = useState(true);
  const text = copy[status];

  const banner = (
    <Banner variant={variant} status={status} contrast={contrast} dismissible={dismissible} open={open} onOpenChange={setOpen}>
      <BannerTitle>{text.title}</BannerTitle>
      {description && <BannerDescription>{text.description}</BannerDescription>}
      {(primaryAction || secondaryAction || ghostAction) && (
        <BannerActions>
          {primaryAction && <BannerAction variant="primary">{text.actions[0]}</BannerAction>}
          {secondaryAction && <BannerAction>{text.actions[1]}</BannerAction>}
          {ghostAction && <BannerAction variant="ghost">{text.actions[2]}</BannerAction>}
        </BannerActions>
      )}
    </Banner>
  );
  const show = (
    <Button
      variant="ghost"
      size="compact"
      style={{ visibility: open ? "hidden" : "visible", alignSelf: "center" }}
      onClick={() => setOpen(true)}
    >
      Show banner
    </Button>
  );

  if (variant === "fixed") return <Page height={280} action={show} banner={banner} />;

  return (
    <div ref={holdHeight} style={{ display: "flex", flexDirection: "column", gap: 12, width: "100%", maxWidth: 560 }}>
      <Bars count={2} />
      {banner}
      <Bars count={2} />
      {show}
    </div>
  );
}
