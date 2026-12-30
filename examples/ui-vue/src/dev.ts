import { runDevPage } from "@zerx-ui/core/live";
import { mount } from "./live.ts";

runDevPage(mount, Object.keys(import.meta.glob("./demos/*/*.vue")));
