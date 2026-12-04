/**
 * Web Worker for QR image encoding.
 * Receives raw RGBA pixels from main thread and encodes them into
 * heavy formats (AVIF, WebP, TIFF) without blocking the UI.
 *
 * Protocol:
 * - Main → Worker: { type: 'encode', id, pixels: ArrayBuffer, width, height, format }
 * - Worker → Main: { type: 'result', id, bytes: ArrayBuffer, extension, mime }
 * - Worker → Main: { type: 'error', id, message: string }
 * - Worker → Main: { type: 'ready' }
 */

// eslint-disable-next-line @typescript-eslint/no-explicit-any
let wasm: any = null;

const FORMAT_META = [
	{ id: 0, extension: "png", mime: "image/png" },
	{ id: 1, extension: "jpg", mime: "image/jpeg" },
	{ id: 2, extension: "webp", mime: "image/webp" },
	{ id: 3, extension: "avif", mime: "image/avif" },
	{ id: 4, extension: "tiff", mime: "image/tiff" },
] as const;

async function initWasm(): Promise<void> {
	if (wasm) return;
	const wasmModule = await import("../../qrcode-pkg/qrco_wasm");
	await wasmModule.default();
	wasm = wasmModule;
}

async function encodePixels(
	pixels: ArrayBuffer,
	width: number,
	height: number,
	format: number,
): Promise<{ bytes: ArrayBuffer; extension: string; mime: string }> {
	await initWasm();

	const pixelArray = new Uint8Array(pixels);
	const encoded: Uint8Array = wasm.QrRenderer.encodePixels(
		pixelArray,
		width,
		height,
		format,
	);

	const meta = FORMAT_META.find((f) => f.id === format) ?? FORMAT_META[0]!;

	return {
		bytes: encoded.buffer as ArrayBuffer,
		extension: meta.extension,
		mime: meta.mime,
	};
}

self.onmessage = async (event: MessageEvent) => {
	const { type, id, pixels, width, height, format } = event.data;

	if (type === "encode") {
		try {
			const result = await encodePixels(pixels, width, height, format);
			(self as unknown as Worker).postMessage(
				{ type: "result", id, ...result },
				[result.bytes],
			);
		} catch (err) {
			const message =
				err instanceof Error ? err.message : "Unknown worker error";
			(self as unknown as Worker).postMessage({ type: "error", id, message });
		}
	}
};

(self as unknown as Worker).postMessage({ type: "ready" });
