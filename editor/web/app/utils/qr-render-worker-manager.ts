/**
 * Manager for the QR pixel encoding Web Worker.
 * Offloads heavy image format encoding (AVIF, WebP, TIFF) to a separate thread.
 */

interface PendingRequest {
  resolve: (result: { bytes: ArrayBuffer; extension: string; mime: string }) => void;
  reject: (error: Error) => void;
}

export class QrEncodeWorkerManager {
  private worker: Worker | null = null;
  private isReady = false;
  private pendingRequests = new Map<string, PendingRequest>();
  private requestCounter = 0;
  private initPromise: Promise<void> | null = null;

  async initialize(): Promise<void> {
    if (this.worker && this.isReady) return;
    if (this.initPromise) return this.initPromise;

    this.initPromise = new Promise<void>((resolve, reject) => {
      try {
        this.worker = new Worker(
          new URL('../workers/qr-render-worker.ts', import.meta.url),
          { type: 'module' }
        );

        this.worker.onmessage = (event: MessageEvent) => {
          const data = event.data;
          if (data.type === 'ready') {
            this.isReady = true;
            resolve();
            return;
          }
          this.handleResponse(data);
        };

        this.worker.onerror = (err) => {
          console.error('QR Encode Worker error:', err);
          for (const [, pending] of this.pendingRequests) {
            pending.reject(new Error('Worker error'));
          }
          this.pendingRequests.clear();
          reject(err);
        };

        setTimeout(() => {
          if (!this.isReady) {
            reject(new Error('Worker initialization timeout'));
            this.terminate();
          }
        }, 10000);
      } catch (err) {
        reject(err);
      }
    });

    return this.initPromise;
  }

  get available(): boolean {
    return this.worker !== null && this.isReady;
  }

  /**
   * Encode raw RGBA pixels into a specific image format in the Worker.
   * @param pixels - Raw RGBA pixel buffer (width * height * 4 bytes)
   * @param width - Image width
   * @param height - Image height
   * @param format - Format ID (0=PNG, 1=JPEG, 2=WebP, 3=AVIF, 4=TIFF)
   */
  async encode(
    pixels: ArrayBuffer,
    width: number,
    height: number,
    format: number
  ): Promise<{ blob: Blob; extension: string }> {
    if (!this.available) {
      await this.initialize();
    }

    if (!this.worker) {
      throw new Error('Worker not available');
    }

    const id = `req_${++this.requestCounter}`;

    return new Promise<{ blob: Blob; extension: string }>((resolve, reject) => {
      this.pendingRequests.set(id, {
        resolve: (result) => {
          const blob = new Blob([result.bytes], { type: result.mime });
          resolve({ blob, extension: result.extension });
        },
        reject,
      });

      // Transfer pixel buffer (zero-copy)
      this.worker!.postMessage(
        { type: 'encode', id, pixels, width, height, format },
        [pixels]
      );
    });
  }

  terminate(): void {
    if (this.worker) {
      this.worker.terminate();
      this.worker = null;
    }
    this.isReady = false;
    this.initPromise = null;
    for (const [, pending] of this.pendingRequests) {
      pending.reject(new Error('Worker terminated'));
    }
    this.pendingRequests.clear();
  }

  private handleResponse(data: { type: string; id?: string; bytes?: ArrayBuffer; extension?: string; mime?: string; message?: string }): void {
    const { id } = data;
    if (!id) return;

    const pending = this.pendingRequests.get(id);
    if (!pending) return;
    this.pendingRequests.delete(id);

    if (data.type === 'result') {
      pending.resolve({ bytes: data.bytes!, extension: data.extension!, mime: data.mime! });
    } else if (data.type === 'error') {
      pending.reject(new Error(data.message || 'Unknown worker error'));
    }
  }
}

let _instance: QrEncodeWorkerManager | null = null;

export function getQrEncodeWorker(): QrEncodeWorkerManager {
  if (!_instance) {
    _instance = new QrEncodeWorkerManager();
  }
  return _instance;
}
