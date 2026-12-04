import {
  babelCompatSupport,
  templateCompatSupport,
} from "@embroider/compat/babel";
import { dirname } from "node:path";
import { fileURLToPath } from "node:url";

const projectRoot = dirname(fileURLToPath(import.meta.url));
const isProduction = process.env.NODE_ENV === "production";

export default {
	plugins: [
		[
			"@babel/plugin-transform-typescript",
			{
				allExtensions: true,
				onlyRemoveTypeImports: true,
				allowDeclareFields: true,
			},
		],
		[
			"babel-plugin-ember-template-compilation",
			{
				enableLegacyModules: [
					"ember-cli-htmlbars",
					"ember-cli-htmlbars-inline-precompile",
					"htmlbars-inline-precompile",
				],
				transforms: [...templateCompatSupport()],
			},
		],
		[
			"module:decorator-transforms",
			{
				runtime: {
					import: fileURLToPath(
						import.meta.resolve("decorator-transforms/runtime-esm"),
					),
				},
			},
		],
		[
			"@babel/plugin-transform-runtime",
			{
				absoluteRuntime: projectRoot,
			},
		],
		[
			"@stylexjs/babel-plugin",
			{
				dev: !isProduction,
				runtimeInjection: true,
				unstable_moduleResolution: {
					type: "commonJS",
					rootDir: projectRoot, //
				},
			},
		],
		...babelCompatSupport(),
	],
	generatorOpts: {
		compact: false,
	},
};
