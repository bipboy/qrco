/**
 * Shim for ember-get-config.
 *
 * The original addon uses AMD `require()` to load the app config, which
 * doesn't exist in an Embroider + Vite build. This module re-exports the
 * config loaded via the standard Embroider meta-tag mechanism.
 */
import loadConfigFromMeta from "@embroider/config-meta-loader";

const config = loadConfigFromMeta("web");

export default config;
export const ENV = config;
