import { assert } from "@ember/debug";
import loadConfigFromMeta from "@embroider/config-meta-loader";

const config = loadConfigFromMeta("showcase") as ShowcaseConfig;

assert(
	"config is not an object",
	typeof config === "object" && config !== null,
);
assert(
	"modulePrefix was not detected on your config",
	"modulePrefix" in config && typeof config.modulePrefix === "string",
);
assert(
	"locationType was not detected on your config",
	"locationType" in config && typeof config.locationType === "string",
);
assert(
	"rootURL was not detected on your config",
	"rootURL" in config && typeof config.rootURL === "string",
);
assert(
	"APP was not detected on your config",
	"APP" in config && typeof config.APP === "object",
);

export interface ShowcaseConfig {
	environment: string;
	modulePrefix: string;
	podModulePrefix: string;
	locationType: "history" | "hash" | "none";
	rootURL: string;
	APP: Record<string, unknown>;
	featureFlags: Record<string, boolean>;
	showEmberAnimatedTools: boolean;
	version: string;
	supportLinkUrl: string;
	apiUrl: string;
}

export default config;
