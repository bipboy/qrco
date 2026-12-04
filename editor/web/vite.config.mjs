import { classicEmberSupport, ember, extensions } from "@embroider/vite";
import { babel } from "@rollup/plugin-babel";
import { resolve } from "node:path";
import { defineConfig } from "vite";

export default defineConfig(() => {
	const base = "/";

	return {
		base,
		resolve: {
			alias: {
				"ember-get-config": resolve("./app/shims/ember-get-config.js"),
			},
			dedupe: ["ember-source"],
		},
		plugins: [
			classicEmberSupport(),
			ember(),
			babel({
				babelHelpers: "runtime",
				extensions,
			}),
		],
	};
});
