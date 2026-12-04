import Service from '@ember/service';

export default class CapabilitiesService extends Service {
  async checkWebGPU(): Promise<boolean> {
    if (typeof window === 'undefined' || typeof navigator === 'undefined') {
      console.warn('WebGPU: The environment is not a browser.');
      return false;
    }

    if (!window.isSecureContext) {
      console.warn(
        'WebGPU: A secure context (HTTPS or localhost) is required.'
      );
      return false;
    }

    if (!('gpu' in navigator) || !navigator.gpu) {
      console.warn('WebGPU: The API is not supported by this browser.');
      return false;
    }

    try {
      const adapter = await navigator.gpu.requestAdapter();

      if (!adapter) {
        console.warn(
          'WebGPU: The browser supports the API but could not find a suitable GPU adapter (hardware acceleration may be disabled).'
        );
        return false;
      }

      const device = await adapter.requestDevice();

      if (!device) {
        console.warn(
          'WebGPU: An adapter was found, but the logical device could not be initialized.'
        );
        return false;
      }

      device.destroy();
      console.log('WebGPU: Supported and ready.');
      return true;
    } catch (error) {
      console.error('WebGPU: Initialization failed:', error);
      return false;
    }
  }
}
