import type Owner from "@ember/owner";
import Service from "@ember/service";
import { tracked } from "@glimmer/tracking";
import type { MarkerAsset } from "showcase/types/marker-editor";

/**
 * Library of saved custom finder markers.
 *
 * Session-tracked for reactive UI, persisted to IndexedDB so markers survive a
 * reload. Cloud sync is a later concern; this service is the single source the
 * main editor's finder picker reads custom markers from.
 */

const DB_NAME = "qrco-markers";
const DB_VERSION = 1;
const STORE = "markers";

function openDb(): Promise<IDBDatabase> {
	return new Promise((resolve, reject) => {
		const req = indexedDB.open(DB_NAME, DB_VERSION);
		req.onupgradeneeded = () => {
			const db = req.result;
			if (!db.objectStoreNames.contains(STORE)) {
				db.createObjectStore(STORE, { keyPath: "id" });
			}
		};
		req.onsuccess = () => resolve(req.result);
		req.onerror = () => reject(req.error);
	});
}

function tx<T>(
	db: IDBDatabase,
	mode: IDBTransactionMode,
	run: (store: IDBObjectStore) => IDBRequest<T>,
): Promise<T> {
	return new Promise((resolve, reject) => {
		const transaction = db.transaction(STORE, mode);
		const request = run(transaction.objectStore(STORE));
		request.onsuccess = () => resolve(request.result);
		request.onerror = () => reject(request.error);
	});
}

export default class MarkerLibraryService extends Service {
	/** Reactive list of saved markers (most-recent first). */
	@tracked markers: MarkerAsset[] = [];

	private loaded = false;
	private loadPromise: Promise<void> | null = null;

	constructor(owner: Owner) {
		super(owner);
		void this.load();
	}

	/** Load markers from IndexedDB into the session list (idempotent). */
	load(): Promise<void> {
		if (this.loaded) return Promise.resolve();
		if (this.loadPromise) return this.loadPromise;

		this.loadPromise = this.loadFromStorage();
		return this.loadPromise;
	}

	private async loadFromStorage(): Promise<void> {
		if (typeof indexedDB === "undefined") {
			this.loaded = true;
			return;
		}

		try {
			const db = await openDb();
			const all = await tx<MarkerAsset[]>(db, "readonly", (s) => s.getAll());
			db.close();
			// Ensure every pattern carries its sourceAssetId so highlight matching
			// works by stable identity rather than object reference.
			for (const asset of all) {
				if (asset.pattern && !asset.pattern.sourceAssetId) {
					asset.pattern.sourceAssetId = asset.id;
				}
			}
			this.markers = all.sort((a, b) => b.createdAt - a.createdAt);
		} catch {
			// Storage unavailable (private mode, quota) - stay session-only.
		} finally {
			this.loaded = true;
		}
	}

	get(id: string): MarkerAsset | undefined {
		return this.markers.find((m) => m.id === id);
	}

	/** Persist a marker and prepend it to the session list. */
	async save(asset: MarkerAsset): Promise<void> {
		await this.load();

		// Ensure sourceAssetId is always present for stable highlight matching.
		if (asset.pattern && !asset.pattern.sourceAssetId) {
			asset.pattern.sourceAssetId = asset.id;
		}
		this.markers = [asset, ...this.markers.filter((m) => m.id !== asset.id)];
		try {
			const db = await openDb();
			await tx(db, "readwrite", (s) => s.put(asset));
			db.close();
		} catch {
			// Keep the session copy even if persistence failed.
		}
	}

	/** Remove a marker from storage and the session list. */
	async remove(id: string): Promise<void> {
		await this.load();

		this.markers = this.markers.filter((m) => m.id !== id);
		try {
			const db = await openDb();
			await tx(db, "readwrite", (s) => s.delete(id));
			db.close();
		} catch {
			// Session list already updated.
		}
	}
}

declare module "@ember/service" {
	interface Registry {
		"marker-library": MarkerLibraryService;
	}
}
