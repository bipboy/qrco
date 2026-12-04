/**
 * Single owner of the QR WASM module on the main thread.
 *
 * `wasm-bindgen`'s `default()` initializer must run exactly once per thread -
 * calling it twice re-instantiates the module and invalidates existing object
 * references. Every main-thread consumer (editor display, export panel, code
 * view, thumbnail generation) goes through `loadQrWasm()` so the binding is
 * initialized a single time and the namespace is shared.
 *
 * The render Worker has its own isolated instance (separate thread) and does
 * not use this module.
 */

export type QrWasmModule = typeof import("../../qrcode-pkg/qrco_wasm");

let initPromise: Promise<QrWasmModule> | null = null;

/**
 * Resolve the initialized QR WASM namespace. Idempotent: the underlying
 * `default()` initializer runs only on the first call; subsequent calls await
 * the same promise.
 */
export async function loadQrWasm(): Promise<QrWasmModule> {
	if (!initPromise) {
		initPromise = (async () => {
			const wasm = await import("../../qrcode-pkg/qrco_wasm");
			await wasm.default();
			return wasm;
		})();
	}
	return initPromise;
}
