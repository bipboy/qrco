import { assign, createMachine } from 'xstate';
import type { CustomFinderPattern, MarkerAsset } from '../types/marker-editor';
import { isPatternEmpty } from '../types/marker-editor';
import {
  IDENTITY_TRANSFORM,
  type MarkerTransform,
} from '../utils/marker-transform';
import type { QrValidationReport } from '../utils/qr-render-engine';

/**
 * Custom finder-marker editor - the editor's second mode.
 *
 * The machine only holds interaction state. Async work (sanitize → classify →
 * validate) is driven by the service, which sends result events back, mirroring
 * how the QR editor's display drives generation. Flow:
 *
 *   idle → editing (positioning ⇄ classifying ⇄ validating) → saving → saved
 *
 * `placement` reflects whether the artwork landed on the grid (a non-empty
 * `classifyFinderSvg` result); `validation` reflects whether the resulting code
 * still scans. Validation is no longer live: it only runs on an explicit
 * "Check". Re-classification clears stale reports, but saving does not require
 * a validation result.
 */

export type MarkerPlacement = 'empty' | 'placed';

export interface MarkerEditorContext {
  /** Sanitized source SVG, or null before upload. */
  svg: string | null;
  /** Current placement over the finder grid. */
  transform: MarkerTransform;
  /** User-facing marker name. */
  name: string;
  /** Latest classification result. */
  pattern: CustomFinderPattern | null;
  /** Did the artwork land on the grid? */
  placement: MarkerPlacement;
  /** Latest background scannability report. */
  validation: QrValidationReport | null;
  /** A classify/validate cycle is in flight. */
  isBusy: boolean;
  error: string | null;
}

export type MarkerEditorEvent =
  | { type: 'UPLOAD_SVG'; svg: string }
  | {
      type: 'LOAD_ASSET';
      svg: string;
      transform: MarkerTransform;
      name: string;
    }
  | { type: 'UPDATE_TRANSFORM'; transform: MarkerTransform }
  | { type: 'MARKER_CLASSIFIED'; pattern: CustomFinderPattern }
  | { type: 'MARKER_VALIDATED'; report: QrValidationReport }
  | { type: 'MARKER_FAILED'; error: string }
  | { type: 'SET_NAME'; name: string }
  | { type: 'SAVE' }
  | { type: 'SAVED'; asset: MarkerAsset }
  | { type: 'RESET' };

const initialContext: MarkerEditorContext = {
  svg: null,
  transform: { ...IDENTITY_TRANSFORM },
  name: '',
  pattern: null,
  placement: 'empty',
  validation: null,
  isBusy: false,
  error: null,
};

export const markerEditorMachine = createMachine(
  {
    id: 'markerEditor',
    initial: 'idle',
    context: initialContext,
    types: {
      context: {} as MarkerEditorContext,
      events: {} as MarkerEditorEvent,
    },
    states: {
      /** No artwork yet - waiting for an upload. */
      idle: {
        on: {
          UPLOAD_SVG: {
            target: 'editing',
            actions: ['acceptUpload'],
          },
        },
      },

      /**
       * Interactive placement. The service re-classifies on every transform
       * change (driving the live preview and "placed" state) and sends the
       * result back here. Scannability validation is explicit and is reported
       * via MARKER_VALIDATED.
       */
      editing: {
        on: {
          UPDATE_TRANSFORM: {
            actions: ['setTransform', 'markBusy'],
          },
          MARKER_CLASSIFIED: {
            actions: ['setPattern', 'clearBusy'],
          },
          MARKER_VALIDATED: {
            actions: ['setValidation'],
          },
          MARKER_FAILED: {
            actions: ['setError', 'clearBusy'],
          },
          SET_NAME: {
            actions: ['setName'],
          },
          SAVE: {
            target: 'saving',
            guard: 'canSave',
          },
          RESET: {
            target: 'idle',
            actions: ['reset'],
          },
        },
      },

      /** Persisting the asset (service performs the write). */
      saving: {
        on: {
          SAVED: { target: 'saved' },
          MARKER_FAILED: {
            target: 'editing',
            actions: ['setError'],
          },
        },
      },

      /** Asset stored; the main editor can now select it. */
      saved: {
        on: {
          RESET: { target: 'idle', actions: ['reset'] },
        },
      },
    },
    on: {
      // A fresh upload starts a new session from any state (including
      // `saved`), so the user can replace the artwork without first
      // resetting. Mode switches (qr ⇄ marker) deliberately preserve state;
      // this does not.
      UPLOAD_SVG: { target: '.editing', actions: ['acceptUpload'] },
      // Re-open an existing saved marker for editing: load its sanitized
      // SVG, placement and name in one shot (the service tracks the asset id
      // so saving overwrites rather than duplicates).
      LOAD_ASSET: { target: '.editing', actions: ['acceptAsset'] },
      RESET: { target: '.idle', actions: ['reset'] },
    },
  },
  {
    actions: {
      acceptUpload: assign({
        svg: ({ event }) => (event as { svg: string }).svg,
        transform: () => ({ ...IDENTITY_TRANSFORM }),
        pattern: () => null,
        placement: () => 'empty' as MarkerPlacement,
        validation: () => null,
        error: () => null,
        isBusy: () => true,
      }),
      acceptAsset: assign({
        svg: ({ event }) => (event as { svg: string }).svg,
        transform: ({ event }) => ({
          ...(event as { transform: MarkerTransform }).transform,
        }),
        name: ({ event }) => (event as { name: string }).name,
        pattern: () => null,
        placement: () => 'empty' as MarkerPlacement,
        validation: () => null,
        error: () => null,
        isBusy: () => true,
      }),
      setTransform: assign({
        transform: ({ event }) =>
          (event as { transform: MarkerTransform }).transform,
      }),
      setPattern: assign({
        pattern: ({ event }) =>
          (event as { pattern: CustomFinderPattern }).pattern,
        placement: ({ event }) =>
          isPatternEmpty((event as { pattern: CustomFinderPattern }).pattern)
            ? ('empty' as MarkerPlacement)
            : ('placed' as MarkerPlacement),
        // Any re-classification means the geometry changed, so a prior
        // scannability report no longer applies - drop it. The user can re-check
        // to refresh the verdict; saving does not require one.
        validation: () => null,
      }),
      setValidation: assign({
        validation: ({ event }) =>
          (event as { report: QrValidationReport }).report,
      }),
      setName: assign({
        name: ({ event }) => (event as { name: string }).name,
      }),
      setError: assign({
        error: ({ event }) => (event as { error: string }).error,
      }),
      markBusy: assign({ isBusy: () => true, error: () => null }),
      clearBusy: assign({ isBusy: () => false }),
      reset: assign(() => ({
        ...initialContext,
        transform: { ...IDENTITY_TRANSFORM },
      })),
    },
    guards: {
      canSave: ({ context }) => context.placement === 'placed',
    },
  }
);

export type MarkerEditorMachine = typeof markerEditorMachine;
