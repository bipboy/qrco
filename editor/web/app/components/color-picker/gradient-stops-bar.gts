import { fn } from '@ember/helper';
import { on } from '@ember/modifier/on';
import { action } from '@ember/object';
import { htmlSafe } from '@ember/template';
import Component from '@glimmer/component';
import { t } from 'ember-intl';
import { formatRgb, parse } from 'culori';
import { cn } from './gradient-stops-bar.stylex';
import { clampPosition, type GradientStop } from './gradient-types.ts';

/**
 * Figma-style editable gradient stops bar.
 *
 * - Renders a preview track of the stops.
 * - Each stop is a draggable handle (mouse/touch/stylus via pointer capture).
 * - Click on empty track adds a stop at that position.
 * - Click a handle selects it; double-click or the host's delete removes it.
 * - Enforces a minimum of two stops.
 *
 * Pure presentational/interaction component: it owns no gradient state, only
 * emits changes via callbacks.
 */
interface GradientStopsBarSignature {
  Args: {
    stops: GradientStop[];
    selectedIndex: number;
    onSelect: (index: number) => void;
    onChange: (stops: GradientStop[], selectedIndex: number) => void;
  };
  Element: HTMLDivElement;
}

const MIN_STOPS = 2;

export default class GradientStopsBar extends Component<GradientStopsBarSignature> {
  cn = cn;

  private trackEl?: HTMLElement;
  private draggingIndex: number | null = null;
  private rafId: number | null = null;
  private pendingClientX: number | null = null;

  willDestroy(): void {
    super.willDestroy();
    if (this.rafId !== null) cancelAnimationFrame(this.rafId);
  }

  get trackStyle() {
    const sorted = [...this.args.stops].sort((a, b) => a.position - b.position);
    const stops = sorted
      .map((s) => `${this.toRgb(s.color)} ${s.position}%`)
      .join(', ');
    return htmlSafe(`background: linear-gradient(to right, ${stops});`);
  }

  private toRgb(color: string): string {
    const parsed = parse(color);
    return parsed ? formatRgb(parsed) : 'transparent';
  }

  handleStyle = (stop: GradientStop) => {
    return htmlSafe(`left: ${stop.position}%;`);
  };

  handleInnerStyle = (stop: GradientStop) => {
    return htmlSafe(`background-color: ${this.toRgb(stop.color)};`);
  };

  handleClass = (index: number): string | undefined => {
    return index === this.args.selectedIndex
      ? this.cn.handleSelected
      : this.cn.handle;
  };

  // ── Add stop on track click ──

  @action
  onTrackPointerDown(event: Event): void {
    const e = event as PointerEvent;
    // Ignore clicks that landed on a handle (handled separately).
    if ((e.target as HTMLElement).dataset['cpStop'] !== undefined) return;
    this.trackEl = e.currentTarget as HTMLElement;
    const position = this.positionFromClientX(e.clientX);
    const color = this.colorAtPosition(position);
    const stops = [...this.args.stops, { color, position }].sort(
      (a, b) => a.position - b.position
    );
    const selectedIndex = stops.findIndex((s) => s.position === position);
    this.args.onChange(stops, selectedIndex);
  }

  /** Linear interpolation of color between surrounding stops (sRGB). */
  private colorAtPosition(position: number): string {
    const sorted = [...this.args.stops].sort((a, b) => a.position - b.position);
    if (sorted.length === 0) return '#000000';
    let lower = sorted[0] as GradientStop;
    let upper = sorted[sorted.length - 1] as GradientStop;
    for (let i = 0; i < sorted.length - 1; i++) {
      const a = sorted[i] as GradientStop;
      const b = sorted[i + 1] as GradientStop;
      if (position >= a.position && position <= b.position) {
        lower = a;
        upper = b;
        break;
      }
    }
    const span = upper.position - lower.position || 1;
    const tt = (position - lower.position) / span;
    const lerp = (x: number, y: number): number => x + (y - x) * tt;
    const rgbA = parse(this.toRgb(lower.color)) as {
      r: number;
      g: number;
      b: number;
    };
    const rgbB = parse(this.toRgb(upper.color)) as {
      r: number;
      g: number;
      b: number;
    };
    return formatRgb({
      mode: 'rgb',
      r: lerp(rgbA.r, rgbB.r),
      g: lerp(rgbA.g, rgbB.g),
      b: lerp(rgbA.b, rgbB.b),
    });
  }

  // ── Drag a stop ──

  @action
  onHandlePointerDown(index: number, event: Event): void {
    const e = event as PointerEvent;
    e.stopPropagation();
    const handle = e.currentTarget as HTMLElement;
    handle.setPointerCapture(e.pointerId);
    this.trackEl =
      (handle.closest('[data-cp-stops-track]') as HTMLElement) ?? undefined;
    this.draggingIndex = index;
    this.args.onSelect(index);
  }

  @action
  onHandlePointerMove(index: number, event: Event): void {
    if (this.draggingIndex !== index) return;
    const e = event as PointerEvent;
    this.pendingClientX = e.clientX;
    if (this.rafId === null) {
      this.rafId = requestAnimationFrame(() => {
        this.rafId = null;
        this.flushDrag(index);
      });
    }
  }

  @action
  onHandlePointerUp(index: number, event: Event): void {
    if (this.draggingIndex !== index) return;
    const e = event as PointerEvent;
    this.flushDrag(index);
    const handle = e.currentTarget as HTMLElement;
    if (handle.hasPointerCapture(e.pointerId)) {
      handle.releasePointerCapture(e.pointerId);
    }
    this.draggingIndex = null;
  }

  private flushDrag(index: number): void {
    if (this.rafId !== null) {
      cancelAnimationFrame(this.rafId);
      this.rafId = null;
    }
    if (this.pendingClientX === null) return;
    const position = this.positionFromClientX(this.pendingClientX);
    this.pendingClientX = null;
    const stops = this.args.stops.map((s, i) =>
      i === index ? { ...s, position } : s
    );
    // Re-sort and track where the dragged stop landed.
    const tagged = stops.map((s, i) => ({ s, dragged: i === index }));
    tagged.sort((a, b) => a.s.position - b.s.position);
    const newStops = tagged.map((x) => x.s);
    const newIndex = tagged.findIndex((x) => x.dragged);
    this.args.onChange(newStops, newIndex);
  }

  private positionFromClientX(clientX: number): number {
    const track = this.trackEl;
    if (!track) return 0;
    const rect = track.getBoundingClientRect();
    if (rect.width === 0) return 0;
    return clampPosition(
      Math.round(((clientX - rect.left) / rect.width) * 100)
    );
  }

  // ── Delete via keyboard / double-click ──

  @action
  onHandleKeydown(index: number, event: Event): void {
    const e = event as KeyboardEvent;
    if (e.key === 'Delete' || e.key === 'Backspace') {
      e.preventDefault();
      this.removeStop(index);
    } else if (e.key === 'ArrowLeft' || e.key === 'ArrowRight') {
      e.preventDefault();
      const delta = e.key === 'ArrowLeft' ? -1 : 1;
      const step = e.shiftKey ? 10 : 1;
      const stop = this.args.stops[index];
      if (!stop) return;
      const position = clampPosition(stop.position + delta * step);
      const stops = this.args.stops.map((s, i) =>
        i === index ? { ...s, position } : s
      );
      this.args.onChange(stops, index);
    }
  }

  @action
  onHandleDblClick(index: number): void {
    this.removeStop(index);
  }

  private removeStop(index: number): void {
    if (this.args.stops.length <= MIN_STOPS) return;
    const stops = this.args.stops.filter((_, i) => i !== index);
    const selectedIndex = Math.max(0, Math.min(index, stops.length - 1));
    this.args.onChange(stops, selectedIndex);
  }

  <template>
    <div class={{this.cn.root}} ...attributes>
      <div
        data-cp-stops-track="true"
        class={{this.cn.trackWrap}}
        {{on "pointerdown" this.onTrackPointerDown}}
      >
        <div class={{this.cn.track}} style={{this.trackStyle}} />
        <div class={{this.cn.handles}}>
          {{#each @stops as |stop index|}}
            <button
              type="button"
              data-cp-stop="true"
              class={{this.handleClass index}}
              style={{this.handleStyle stop}}
              aria-label={{t "color.gradient.stop" position=stop.position}}
              {{on "pointerdown" (fn this.onHandlePointerDown index)}}
              {{on "pointermove" (fn this.onHandlePointerMove index)}}
              {{on "pointerup" (fn this.onHandlePointerUp index)}}
              {{on "pointercancel" (fn this.onHandlePointerUp index)}}
              {{on "keydown" (fn this.onHandleKeydown index)}}
              {{on "dblclick" (fn this.onHandleDblClick index)}}
            >
              <span
                data-cp-stop="true"
                class={{this.cn.handleInner}}
                style={{this.handleInnerStyle stop}}
              />
            </button>
          {{/each}}
        </div>
      </div>
    </div>
  </template>
}
