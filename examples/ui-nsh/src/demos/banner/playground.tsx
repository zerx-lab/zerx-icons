import { signal, View } from "nsh";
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
} from "zerx-ui-nsh";
import { Bars, Page } from "./page";

const copy: Record<BannerStatus, { title: string; description: string; actions: [string, string, string] }> = {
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

export default function Playground(props: Props) {
  const open = signal(true);
  // 记住出现过的最大高度:横幅关掉后页面不缩。
  const tallest = signal(0);
  const fixed = () => props.variant === "fixed";
  const text = () => copy[props.status ?? "success"];
  const primary = () => props.primaryAction ?? true;
  const secondary = () => props.secondaryAction ?? true;
  const ghost = () => props.ghostAction ?? false;

  const banner = () => (
    <Banner
      variant={props.variant ?? "inline"}
      status={props.status ?? "success"}
      contrast={props.contrast ?? "low"}
      dismissible={props.dismissible ?? true}
      open={open()}
      onOpenChange={({ value }) => open.set(value)}
    >
      <BannerTitle>{text().title}</BannerTitle>
      <If when={props.description ?? true}>
        <BannerDescription>{text().description}</BannerDescription>
      </If>
      <If when={primary() || secondary() || ghost()}>
        <BannerActions>
          <If when={primary()}>
            <BannerAction variant="primary">{text().actions[0]}</BannerAction>
          </If>
          <If when={secondary()}>
            <BannerAction>{text().actions[1]}</BannerAction>
          </If>
          <If when={ghost()}>
            <BannerAction variant="ghost">{text().actions[2]}</BannerAction>
          </If>
        </BannerActions>
      </If>
    </Banner>
  );
  const show = () => (
    <Button
      variant="ghost"
      size="compact"
      class="self-center"
      style={{ visibility: open() ? "hidden" : "visible" }}
      onClick={() => open.set(true)}
    >
      Show banner
    </Button>
  );

  return (
    <View class="w-[560px] max-w-full">
      <If when={fixed()}>
        <Page height={280} action={show()} banner={banner()} />
      </If>
      <If when={!fixed()}>
        <View
          class="gap-3"
          style={{ minHeight: tallest() }}
          onLayout={({ bounds }) => tallest.update((height) => Math.max(height, bounds.size.height))}
        >
          <Bars count={2} />
          {banner()}
          <Bars count={2} />
          {show()}
        </View>
      </If>
    </View>
  );
}
