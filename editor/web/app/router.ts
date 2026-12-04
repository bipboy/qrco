/** biome-ignore-all lint/suspicious/useIterableCallbackReturn: ignore */
import EmberRouter from "@embroider/router";
import config from "showcase/config/environment";

export default class Router extends EmberRouter {
	location = config.locationType;
	rootURL = config.rootURL;
}

Router.map(function () {
	this.route("app", { path: "/" });
	this.route("catch-all", { path: "/*path" });
});
