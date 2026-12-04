import Service from "@ember/service";
import config, { type ShowcaseConfig } from "showcase/config/environment";

export default class ConfigService extends Service {
	config = {
		api_version: "v1",
		feature_flags: config.featureFlags,
		version: config.version,
		support_link_url: config.supportLinkUrl,
		environment: config.environment,
		apiUrl: config.apiUrl,
		rootURL: config.rootURL,
	};

	setConfig(param: ShowcaseConfig) {
		// eslint-disable-next-line ember/classic-decorator-no-classic-methods
		this.set("config", param);

		// Set API version.
		this.config.api_version = "v1";
	}
}

declare module "@ember/service" {
	interface Registry {
		config: ConfigService;
	}
}
