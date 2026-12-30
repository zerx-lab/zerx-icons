import { runDevPage } from "@zerx-ui/core/live";
import { mount } from "./live.svelte.ts";

runDevPage(mount, Object.keys(import.meta.glob("./demos/*/*.svelte")));
