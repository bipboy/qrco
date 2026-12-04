import { assign, createMachine, fromPromise } from 'xstate';
import type {
  ContentData,
  QrBackgroundSettings,
  QrCenterImageSettings,
  QrFinderSettings,
  QrGenerationSettings,
  QrGradientSettings,
  QrIndividualFinderSettings,
  QrModuleSettings,
  QrRenderSettings,
  QrSettings,
} from '../types/qr-editor';
import { DEFAULT_QR_SETTINGS } from '../types/qr-editor';
import { validateContentForGeneration } from '../utils/content-validation';

// Event type helpers
type SelectContentEvent = { type: 'SELECT_CONTENT'; contentId: string };
type UpdateContentEvent = { type: 'UPDATE_CONTENT'; data: ContentData };
type UpdateGenerationEvent = {
  type: 'UPDATE_GENERATION';
  updates: Partial<QrGenerationSettings>;
};
type UpdateRenderEvent = {
  type: 'UPDATE_RENDER';
  updates: Partial<QrRenderSettings>;
};
type UpdateBackgroundEvent = {
  type: 'UPDATE_BACKGROUND';
  updates: Partial<QrBackgroundSettings>;
};
type UpdateModuleEvent = {
  type: 'UPDATE_MODULE';
  updates: Partial<QrModuleSettings>;
};
type UpdateFinderEvent = {
  type: 'UPDATE_FINDER';
  updates: Partial<QrFinderSettings>;
};
type UpdateIndividualFindersEvent = {
  type: 'UPDATE_INDIVIDUAL_FINDERS';
  updates: Partial<QrIndividualFinderSettings>;
};
type UpdateGradientEvent = {
  type: 'UPDATE_GRADIENT';
  updates: Partial<QrGradientSettings>;
};
type UpdateCenterImageEvent = {
  type: 'UPDATE_CENTER_IMAGE';
  updates: Partial<QrCenterImageSettings>;
};
type UploadImageProgressEvent = {
  type: 'UPLOAD_IMAGE_PROGRESS';
  progress: number;
};
type UploadImageFailedEvent = { type: 'UPLOAD_IMAGE_FAILED'; error: string };
type QrGenerationFailedEvent = { type: 'QR_GENERATION_FAILED'; error: string };
/**
 * QR Editor Machine Context
 * Holds all data needed for the QR editor state machine
 */
export interface QrEditorContext {
  // QR Settings
  settings: QrSettings;

  // Content Management
  currentContentId: string | null;
  contentData: Record<string, ContentData>;

  // UI State
  isGenerating: boolean;
  error: string | null;
  uploadProgress: number; // 0-100
  hasGeneratedQr: boolean; // Track if QR was ever successfully generated
  contentChanged: boolean; // Track if content changed since last generation

  // WASM Module
  wasmInitialized: boolean;
  // Validation errors produced during validation step
  validationErrors?: Record<string, string> | null;
}

/**
 * QR Editor Machine Events
 */
export type QrEditorEvent =
  | { type: 'INITIALIZE_WASM' }
  | { type: 'WASM_INITIALIZED' }
  | { type: 'WASM_FAILED'; error: string }
  | SelectContentEvent
  | UpdateContentEvent
  | { type: 'GENERATE_QR' }
  | { type: 'QR_GENERATED' }
  | QrGenerationFailedEvent
  | { type: 'UPDATE_RANDOM_DESIGN'; settings: QrSettings }
  | { type: 'UPLOAD_IMAGE_START'; file: File }
  | UploadImageProgressEvent
  | { type: 'UPLOAD_IMAGE_SUCCESS' }
  | UploadImageFailedEvent
  | UpdateGenerationEvent
  | UpdateRenderEvent
  | UpdateBackgroundEvent
  | UpdateModuleEvent
  | UpdateFinderEvent
  | UpdateIndividualFindersEvent
  | UpdateGradientEvent
  | UpdateCenterImageEvent
  | { type: 'AUTO_UPDATE_TRIGGER' }
  | { type: 'RESET' }
  | { type: 'RETRY' }
  | { type: 'CLEAR_ERROR' };

/**
 * Initial context
 */
const initialContext: QrEditorContext = {
  settings: { ...DEFAULT_QR_SETTINGS },
  currentContentId: '1',
  contentData: {
    '1': { url: 'https://bipboys.com' },
  },
  isGenerating: false,
  error: null,
  uploadProgress: 0,
  hasGeneratedQr: false,
  contentChanged: false,
  wasmInitialized: false,
  validationErrors: null,
};

/**
 * QR Editor State Machine
 * Manages the state of the QR code editor application
 */
export const qrEditorMachine = createMachine(
  {
    id: 'qrEditor',
    initial: 'idle',
    context: initialContext,
    types: {
      context: {} as QrEditorContext,
      events: {} as QrEditorEvent,
    },
    states: {
      /**
       * Initial state - waiting for WASM initialization
       */
      idle: {
        on: {
          INITIALIZE_WASM: 'initializingWasm',
          GENERATE_QR: {
            target: 'validating',
          },
          UPDATE_RANDOM_DESIGN: {
            target: 'validating',
            actions: 'updateRandomDesign',
          },
          SELECT_CONTENT: {
            actions: ['selectContent', 'clearValidationErrors'],
          },
          UPDATE_CONTENT: {
            actions: ['updateContent', 'clearValidationErrors'],
          },
          UPDATE_GENERATION: [
            {
              target: 'generating',
              guard: 'hasValidQr',
              actions: ['updateGeneration', 'clearValidationErrors'],
            },
            {
              actions: ['updateGeneration', 'clearValidationErrors'],
            },
          ],
          UPDATE_RENDER: [
            {
              target: 'generating',
              guard: 'hasValidQr',
              actions: ['updateRender', 'clearValidationErrors'],
            },
            {
              actions: ['updateRender', 'clearValidationErrors'],
            },
          ],
          UPDATE_BACKGROUND: [
            {
              target: 'generating',
              guard: 'hasValidQr',
              actions: ['updateBackground', 'clearValidationErrors'],
            },
            {
              actions: ['updateBackground', 'clearValidationErrors'],
            },
          ],
          UPDATE_MODULE: [
            {
              target: 'generating',
              guard: 'hasValidQr',
              actions: ['updateModule', 'clearValidationErrors'],
            },
            {
              actions: ['updateModule', 'clearValidationErrors'],
            },
          ],
          UPDATE_FINDER: [
            {
              target: 'generating',
              guard: 'hasValidQr',
              actions: ['updateFinder', 'clearValidationErrors'],
            },
            {
              actions: ['updateFinder', 'clearValidationErrors'],
            },
          ],
          UPDATE_INDIVIDUAL_FINDERS: [
            {
              target: 'generating',
              guard: 'hasValidQr',
              actions: ['updateIndividualFinders', 'clearValidationErrors'],
            },
            {
              actions: ['updateIndividualFinders', 'clearValidationErrors'],
            },
          ],
          UPDATE_GRADIENT: [
            {
              target: 'generating',
              guard: 'hasValidQr',
              actions: ['updateGradient', 'clearValidationErrors'],
            },
            {
              actions: ['updateGradient', 'clearValidationErrors'],
            },
          ],
          UPDATE_CENTER_IMAGE: [
            {
              target: 'generating',
              guard: 'hasValidQr',
              actions: ['updateCenterImage', 'clearValidationErrors'],
            },
            {
              actions: ['updateCenterImage', 'clearValidationErrors'],
            },
          ],
          RESET: {
            target: 'idle',
            actions: ['reset', 'clearValidationErrors'],
          },
          CLEAR_ERROR: {
            actions: 'clearError',
          },
          AUTO_UPDATE_TRIGGER: {
            target: 'validating',
          },
        },
      },

      /**
       * Validating content before generation (async)
       */
      validating: {
        invoke: {
          src: 'validateContent',
          input: ({ context }) => context,
          onDone: {
            target: 'generating',
            actions: assign({
              validationErrors: () => null,
            }),
          },
          onError: {
            target: 'error',
            actions: assign({
              validationErrors: ({ event }) => {
                const error = event.error as Error & {
                  data?: Record<string, string>;
                };
                return error?.data ?? null;
              },
              error: () => 'validation.content',
            }),
          },
        },
      },

      /**
       * Initializing WASM module
       */
      initializingWasm: {
        invoke: {
          src: 'initializeWasm',
          onDone: {
            target: 'idle',
            actions: 'markWasmInitialized',
          },
          onError: {
            target: 'error',
            actions: assign({
              error: () => 'Failed to initialize WASM',
            }),
          },
        },
      },

      /**
       * Generating QR code
       */
      generating: {
        entry: assign({
          isGenerating: true,
        }),
        on: {
          QR_GENERATED: {
            target: 'idle',
            actions: assign({
              isGenerating: false,
              hasGeneratedQr: true,
              contentChanged: false,
            }),
          },
          QR_GENERATION_FAILED: {
            target: 'error',
            actions: assign({
              isGenerating: false,
              error: ({ event }) => event.error,
            }),
          },
          SELECT_CONTENT: {
            actions: ['selectContent', 'clearValidationErrors'],
          },
          UPDATE_CONTENT: {
            actions: ['updateContent', 'clearValidationErrors'],
          },
          UPDATE_GENERATION: {
            actions: ['updateGeneration', 'clearValidationErrors'],
          },
          UPDATE_RENDER: {
            actions: ['updateRender', 'clearValidationErrors'],
          },
          UPDATE_BACKGROUND: {
            actions: ['updateBackground', 'clearValidationErrors'],
          },
          UPDATE_MODULE: {
            actions: ['updateModule', 'clearValidationErrors'],
          },
          UPDATE_FINDER: {
            actions: ['updateFinder', 'clearValidationErrors'],
          },
          UPDATE_INDIVIDUAL_FINDERS: {
            actions: ['updateIndividualFinders', 'clearValidationErrors'],
          },
          UPDATE_GRADIENT: {
            actions: ['updateGradient', 'clearValidationErrors'],
          },
          UPDATE_CENTER_IMAGE: {
            actions: ['updateCenterImage', 'clearValidationErrors'],
          },
        },
      },

      /**
       * Uploading image
       */
      uploading: {
        on: {
          UPLOAD_IMAGE_PROGRESS: {
            actions: assign({
              uploadProgress: ({ event }) => event.progress,
            }),
          },
          UPLOAD_IMAGE_SUCCESS: {
            target: 'idle',
            actions: assign({
              uploadProgress: 0,
            }),
          },
          UPLOAD_IMAGE_FAILED: {
            target: 'error',
            actions: assign({
              error: ({ event }) => event.error,
              uploadProgress: 0,
            }),
          },
        },
      },

      /**
       * Error state
       */
      error: {
        on: {
          RETRY: 'idle',
          CLEAR_ERROR: {
            target: 'idle',
            actions: 'clearError',
          },
          GENERATE_QR: {
            target: 'validating',
            actions: assign({
              error: () => null,
              validationErrors: () => null,
            }),
          },
          UPDATE_RANDOM_DESIGN: {
            target: 'validating',
            actions: [
              'updateRandomDesign',
              assign({
                error: () => null,
                validationErrors: () => null,
              }),
            ],
          },
          SELECT_CONTENT: {
            actions: ['selectContent', 'clearValidationErrors'],
          },
          UPDATE_CONTENT: {
            actions: ['updateContent', 'clearValidationErrors', 'clearError'],
          },
          RESET: {
            target: 'idle',
            actions: 'reset',
          },
        },
      },
    },
    on: {
      RESET: {
        target: '.idle',
        actions: ['reset', 'clearValidationErrors'],
      },
    },
  },
  {
    actions: {
      /**
       * Select content by ID
       */
      selectContent: assign({
        currentContentId: ({ event }) => {
          const e = event as SelectContentEvent;
          return e.contentId;
        },
        contentChanged: false, // Reset content changed flag when switching content type
      }),

      /**
       * Update content data and check if it changed
       */
      updateContent: assign({
        contentData: ({ context, event }) => {
          const e = event as UpdateContentEvent;
          if (!context.currentContentId) return context.contentData;
          return {
            ...context.contentData,
            [context.currentContentId]: e.data,
          };
        },
        contentChanged: ({ context, event }) => {
          // Only mark as changed if we have already generated QR before
          if (!context.hasGeneratedQr) return context.contentChanged;

          const e = event as UpdateContentEvent;
          if (!context.currentContentId) return context.contentChanged;

          const currentData = context.contentData[context.currentContentId];
          const newData = e.data;

          // Check if data actually changed and new data is not empty
          const dataChanged =
            JSON.stringify(currentData) !== JSON.stringify(newData);
          const hasValidData =
            newData &&
            Object.values(newData).some(
              (value) => value !== null && value !== undefined && value !== ''
            );

          return dataChanged && hasValidData;
        },
      }),

      /**
       * Update generation settings
       */
      updateGeneration: assign({
        settings: ({ context, event }) => {
          const e = event as UpdateGenerationEvent;
          return {
            ...context.settings,
            generation: {
              ...context.settings.generation,
              ...e.updates,
            },
          };
        },
      }),

      /**
       * Update render settings
       */
      updateRender: assign({
        settings: ({ context, event }) => {
          const e = event as UpdateRenderEvent;
          return {
            ...context.settings,
            render: {
              ...context.settings.render,
              ...e.updates,
            },
          };
        },
      }),

      /**
       * Update background settings
       */
      updateBackground: assign({
        settings: ({ context, event }) => {
          const e = event as UpdateBackgroundEvent;
          return {
            ...context.settings,
            background: {
              ...context.settings.background,
              ...e.updates,
            },
          };
        },
      }),

      /**
       * Update module settings
       */
      updateModule: assign({
        settings: ({ context, event }) => {
          const e = event as UpdateModuleEvent;
          return {
            ...context.settings,
            module: {
              ...context.settings.module,
              ...e.updates,
            },
          };
        },
      }),

      /**
       * Update finder settings
       */
      updateFinder: assign({
        settings: ({ context, event }) => {
          const e = event as UpdateFinderEvent;
          return {
            ...context.settings,
            finder: {
              ...context.settings.finder,
              ...e.updates,
            },
          };
        },
      }),

      /**
       * Update individual finder settings
       */
      updateIndividualFinders: assign({
        settings: ({ context, event }) => {
          const e = event as UpdateIndividualFindersEvent;
          return {
            ...context.settings,
            individualFinders: {
              ...context.settings.individualFinders,
              ...e.updates,
            },
          };
        },
      }),

      /**
       * Update gradient settings
       */
      updateGradient: assign({
        settings: ({ context, event }) => {
          const e = event as UpdateGradientEvent;
          return {
            ...context.settings,
            gradient: {
              ...context.settings.gradient,
              ...e.updates,
            },
          };
        },
      }),

      /**
       * Update center image settings
       */
      updateCenterImage: assign({
        settings: ({ context, event }) => {
          const e = event as UpdateCenterImageEvent;
          return {
            ...context.settings,
            centerImage: {
              ...context.settings.centerImage,
              ...e.updates,
            },
          };
        },
      }),

      // Clear validation errors
      clearValidationErrors: assign({
        validationErrors: () => null,
      }),

      /**
       * Update settings with random design from service
       */
      updateRandomDesign: assign({
        settings: ({ event }) => {
          const e = event as {
            type: 'UPDATE_RANDOM_DESIGN';
            settings: QrSettings;
          };
          return e.settings;
        },
      }),

      /**
       * Reset to default settings
       */
      /**
       * Reset to initial state (hard reset like page reload)
       */
      reset: assign(() => ({ ...initialContext })),

      /**
       * Clear error message
       */
      clearError: assign({
        error: null,
      }),

      /**
       * Mark WASM as initialized
       */
      markWasmInitialized: assign({
        wasmInitialized: true,
      }),
    },
    guards: {
      /**
       * Check if QR was already successfully generated
       */
      hasValidQr: ({ context }) => {
        return context.hasGeneratedQr;
      },
    },
    actors: {
      /**
       * Initialize WASM module
       */
      initializeWasm: fromPromise(async () => {
        // This will be implemented in the service integration
        // For now, just resolve immediately
        return Promise.resolve();
      }),
      /**
       * Validate content before generation (async wrapper)
       */
      validateContent: fromPromise(
        async ({ input }: { input: QrEditorContext }) => {
          try {
            const res = await validateContentForGeneration(
              input.currentContentId,
              input.contentData
            );

            if (!res.valid) {
              const error = new Error('Validation failed') as Error & {
                data: Record<string, string>;
              };
              error.data = res.errors ?? { _global: 'Validation failed' };
              throw error;
            }
            return res;
          } catch (err) {
            throw err;
          }
        }
      ),
    },
  }
);

export type QrEditorMachine = typeof qrEditorMachine;
