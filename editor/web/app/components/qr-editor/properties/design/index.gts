import {
  BstCheckbox,
  BstIconArrowDownLeft,
  BstIconArrowUpLeft,
  BstIconArrowUpRight,
  BstLabelMedium,
  BstSegment,
  BstSegmentedControl,
} from '@bipboys/basestrom';
import { fn } from '@ember/helper';
import { action } from '@ember/object';
import type Owner from '@ember/owner';
import { service } from '@ember/service';
import { tracked } from '@glimmer/tracking';
import Component from '@glimmer/component';
import { t } from 'ember-intl';
import { eq } from 'ember-truth-helpers';
import ColorPicker from 'showcase/components/color-picker';
import GradientPicker from 'showcase/components/color-picker/gradient-picker.gts';
import type { GradientValue } from 'showcase/components/color-picker/gradient-types';
import SavedMarkers from 'showcase/components/marker-editor/saved-markers.gts';
import type MarkerEditorService from 'showcase/services/marker-editor';
import type QrEditorService from 'showcase/services/qr-editor';
import type { CustomFinderPattern } from 'showcase/types/marker-editor';
import {
  DEFAULT_BG_COLOR_OKLCH,
  DEFAULT_FINDER_COLOR_OKLCH,
  DEFAULT_GRADIENT_COLOR1_OKLCH,
  DEFAULT_GRADIENT_COLOR2_OKLCH,
  DEFAULT_GRADIENT_COLOR3_OKLCH,
  DEFAULT_MODULE_COLOR_OKLCH,
  FINDER_SHAPE_LABELS,
  FinderShape,
  MODULE_SHAPE_LABELS,
  ModuleShape,
  type QrIndividualFinderSettings,
} from 'showcase/types/qr-editor';
import { FINDER_SHAPE_ICON_COMPONENTS } from './finder-pattern-shape-icons';
import { qrGradientToValue, valueToQrGradient } from './gradient-adapter';
import { cn } from './index.stylex';
import { MODULE_SHAPE_ICON_COMPONENTS } from './module-shape-icons';
import ShapeButton, { type ShapeIconComponent } from './shape-button';

export interface QrEditorDesignSignature {
  Args: object;
}

export default class QrEditorDesign extends Component<QrEditorDesignSignature> {
  @service('qr-editor') declare qrEditor: QrEditorService;
  @service('marker-editor') declare markerEditor: MarkerEditorService;

  cn = cn;

  get showFinderColors(): boolean {
    return this.qrEditor.settings.finder.useCustomColor;
  }

  get colorType(): 'solid' | 'gradient' {
    return this.qrEditor.settings.gradient.type === 'none'
      ? 'solid'
      : 'gradient';
  }

  get bgColor(): string {
    return this.qrEditor.settings.background.color;
  }

  get moduleColor(): string {
    return this.qrEditor.settings.module.color;
  }

  get finderColorInner(): string {
    return this.qrEditor.settings.finder.innerColor;
  }

  get finderColorOuter(): string {
    return this.qrEditor.settings.finder.outerColor;
  }

  get gradient(): GradientValue {
    return qrGradientToValue(this.qrEditor.settings.gradient);
  }

  get currentModuleShape() {
    return this.qrEditor.settings?.module.shape ?? 0;
  }

  constructor(owner: Owner, args: QrEditorDesignSignature['Args']) {
    super(owner, args);
  }

  get moduleShapes(): number[] {
    return [
      // Squares (0-4)
      ModuleShape.Square,
      ModuleShape.SquareOrphans,
      ModuleShape.RoundedSquare,
      ModuleShape.RoundedSquareHBar,
      ModuleShape.RoundedSquareVBar,
      // Circles (5-6)
      ModuleShape.Circle,
      ModuleShape.CircleOrphans,
      // Drops (7-10)
      ModuleShape.DropOrphans,
      ModuleShape.DropChaosOrphans,
      ModuleShape.DropRainLeftOrphans,
      ModuleShape.DropRainRightOrphans,
      // Polygons (11-16)
      ModuleShape.OctagonOrphans,
      ModuleShape.PentagonOrphans,
      ModuleShape.HeptagonOrphans,
      ModuleShape.StarOrphans,
      ModuleShape.RhombusOrphans,
      ModuleShape.HexagonOrphans,
      // Squircles (17-18)
      ModuleShape.Squircle,
      ModuleShape.SquircleOrphans,
      // Connected premium (19)
      ModuleShape.Classy,
      // Decorative figures (20)
      ModuleShape.HeartOrphans,
      ModuleShape.CrossOrphans,
      ModuleShape.TriangleOrphans,
      ModuleShape.SparkleOrphans,
      // Connected fluid (24)
      ModuleShape.Fluid,
    ];
  }

  @action getShapeLabel(shape: ModuleShape): string {
    return this.qrEditor.intl.t(MODULE_SHAPE_LABELS[shape]);
  }

  /** Module shape icon component lookup with safe fallback. */
  moduleIcon = (shape: ModuleShape): ShapeIconComponent => {
    return (MODULE_SHAPE_ICON_COMPONENTS[shape] ??
      MODULE_SHAPE_ICON_COMPONENTS[0]) as ShapeIconComponent;
  };

  /** Module shape label lookup with safe fallback. */
  moduleLabel = (shape: ModuleShape): string => {
    return this.qrEditor.intl.t(
      MODULE_SHAPE_LABELS[shape as keyof typeof MODULE_SHAPE_LABELS] ??
        'shape.unknown'
    );
  };

  get currentModuleShapeValue(): number {
    return this.qrEditor.settings?.module.shape ?? 0;
  }

  @action selectModuleShape(shape: number): void {
    this.qrEditor.updateModule({ shape });
  }

  get finderShapes(): number[] {
    return [
      FinderShape.Square,
      FinderShape.Circle,
      FinderShape.RoundedSquare,
      FinderShape.Squircle,
      FinderShape.Octagon,
      FinderShape.Heptagon,
      FinderShape.Hexagon,
      FinderShape.Pentagon,
      FinderShape.Rhombus,
      FinderShape.LeafDiagonalTRBL,
      FinderShape.LeafDiagonalTLBR,
      FinderShape.TicketTop,
      FinderShape.TicketBottom,
      FinderShape.TicketLeft,
      FinderShape.TicketRight,
      FinderShape.DropTL,
      FinderShape.DropTR,
      FinderShape.DropBR,
      FinderShape.DropBL,
      FinderShape.CornerTL,
      FinderShape.CornerTR,
      FinderShape.CornerBR,
      FinderShape.CornerBL,
    ];
  }

  @action getFinderShapeLabel(shape: FinderShape): string {
    return this.qrEditor.intl.t(FINDER_SHAPE_LABELS[shape]);
  }

  /** Finder shape icon component lookup with safe fallback. */
  finderIcon = (shape: FinderShape): ShapeIconComponent => {
    return (FINDER_SHAPE_ICON_COMPONENTS[shape] ??
      FINDER_SHAPE_ICON_COMPONENTS[0]) as ShapeIconComponent;
  };

  /** Finder shape label lookup with safe fallback. */
  finderLabel = (shape: FinderShape): string => {
    return this.qrEditor.intl.t(
      FINDER_SHAPE_LABELS[shape as keyof typeof FINDER_SHAPE_LABELS] ??
        'shape.unknown'
    );
  };

  get currentFinderShapeValue(): number {
    return this.qrEditor.settings?.finder?.shape ?? 0;
  }

  // ── Individual (per-position) finder shapes ────────────────────────

  /**
   * Which finder the single shape grid currently edits when individual mode
   * is on. UI-only state (not persisted): defaults to top-left.
   */
  @tracked activeFinderPosition: 'topLeft' | 'topRight' | 'bottomLeft' =
    'topLeft';

  get individualFindersEnabled(): boolean {
    return this.qrEditor.settings.individualFinders.enabled;
  }

  /** Effective shape for a position: its own override, else the global one. */
  private effectiveShape(
    position: 'topLeft' | 'topRight' | 'bottomLeft'
  ): number {
    return (
      this.qrEditor.settings.individualFinders[position].shape ??
      this.currentFinderShapeValue
    );
  }

  /**
   * The custom marker applied to the active scope (the active corner in
   * individual mode, else the global finder), or `null` when the scope uses a
   * built-in shape. This is what makes a marker behave like any other finder
   * option: selection, highlighting and clearing all key off the active scope.
   */
  private get scopeCustom(): CustomFinderPattern | null {
    if (this.individualFindersEnabled) {
      return (
        this.qrEditor.settings.individualFinders[this.activeFinderPosition]
          .custom ?? null
      );
    }
    return this.qrEditor.settings.finder.custom ?? null;
  }

  get scopeHasCustom(): boolean {
    return this.scopeCustom !== null;
  }

  /**
   * Shape the single grid highlights: nothing when the active scope uses a
   * custom marker, otherwise the active position's shape in individual mode or
   * the global finder shape.
   */
  get finderGridSelected(): number {
    if (this.scopeHasCustom) return -1;
    return this.individualFindersEnabled
      ? this.effectiveShape(this.activeFinderPosition)
      : this.currentFinderShapeValue;
  }

  @action setActiveFinderPosition({
    activeKey,
  }: {
    activeKey: string | number;
  }): void {
    this.activeFinderPosition = String(activeKey) as
      'topLeft' | 'topRight' | 'bottomLeft';
  }

  /**
   * Single grid click handler: routes to the active position in individual
   * mode, otherwise updates the global finder shape. Picking a built-in shape
   * clears any custom marker in the same scope (a shape and a marker are two
   * choices of the same control, never both).
   */
  @action selectFinderShapeUnified(shape: number): void {
    if (this.individualFindersEnabled) {
      this.patchActiveFinder({ shape, custom: null });
    } else {
      this.qrEditor.updateFinder({ shape, custom: null });
    }
  }

  /**
   * Apply a saved marker as the finder for the active scope - the per-corner
   * `custom` in individual mode, else the global one. Mirrors
   * `selectFinderShapeUnified`: a marker is just another finder option, scoped
   * identically, overriding the built-in shape until a shape is picked again.
   */
  @action selectFinderMarker(pattern: CustomFinderPattern): void {
    if (this.individualFindersEnabled) {
      this.patchActiveFinder({ custom: pattern });
    } else {
      this.qrEditor.updateFinder({ custom: pattern });
    }
  }

  /**
   * The custom marker pattern applied to the active scope (the active corner in
   * individual mode, else the global finder), or `null`. Passed straight to
   * `<SavedMarkers>` so each saved marker can be matched against it. Reading
   * `scopeCustom` keeps this reactive: a tracked `settings` or
   * `activeFinderPosition` change re-evaluates the getter → arg updates →
   * child re-renders.
   */
  get activeFinderPattern(): CustomFinderPattern | null {
    return this.scopeCustom;
  }

  /** Patch the active position's finder config (individual mode only). */
  private patchActiveFinder(
    updates: Partial<QrIndividualFinderSettings['topLeft']>
  ): void {
    const ind = this.qrEditor.settings.individualFinders;
    const position = this.activeFinderPosition;
    this.qrEditor.updateIndividualFinders({
      [position]: { ...ind[position], ...updates },
    });
  }

  /**
   * Toggle between global and per-position finder mode.
   *
   * - On enable: seed each position with the current global shape so the
   *   preview does not jump, then the user can diverge per corner.
   * - On disable: reset all per-position shapes to `null` (inherit) so the
   *   global picker drives all three again.
   */
  @action toggleIndividualFinders(event: Event): void {
    const checked = (event.target as HTMLInputElement).checked;
    const ind = this.qrEditor.settings.individualFinders;

    if (checked) {
      // Seed each corner from the current global finder (shape AND custom) so
      // the preview does not jump; the user then diverges per corner.
      const shape = this.currentFinderShapeValue;
      const custom = this.qrEditor.settings.finder.custom ?? null;
      this.qrEditor.updateIndividualFinders({
        enabled: true,
        topLeft: { ...ind.topLeft, shape, custom },
        topRight: { ...ind.topRight, shape, custom },
        bottomLeft: { ...ind.bottomLeft, shape, custom },
      });
    } else {
      // Back to global control: clear per-position overrides (shape + custom).
      this.qrEditor.updateIndividualFinders({
        enabled: false,
        topLeft: { ...ind.topLeft, shape: null, custom: null },
        topRight: { ...ind.topRight, shape: null, custom: null },
        bottomLeft: { ...ind.bottomLeft, shape: null, custom: null },
      });
    }
  }

  @action handleResetClick(): void {
    this.qrEditor.reset();
  }

  /** Open the custom finder-marker editor (the editor's second mode). */
  @action openMarkerEditor(): void {
    // Reset any leftover state from a previous session so the editor opens
    // clean - no stale SVG in the DOM, no ghost pattern.
    this.markerEditor.reset();
    this.qrEditor.enterMarkerMode();
  }

  @action handleColorTypeChange(mode: 'solid' | 'gradient'): void {
    if (mode === 'solid') {
      this.qrEditor.updateGradient({ type: 'none' });
    } else {
      const currentType = this.qrEditor.settings.gradient.type;
      const gradientType =
        currentType === 'linear' || currentType === 'radial'
          ? currentType
          : 'linear';
      this.qrEditor.updateGradient({ type: gradientType });
    }
  }

  @action handleGradientUpdate(value: GradientValue): void {
    this.qrEditor.updateGradient(valueToQrGradient(value));
  }

  @action handleGradientReset(): void {
    this.qrEditor.updateGradient({
      color1: DEFAULT_GRADIENT_COLOR1_OKLCH,
      color2: DEFAULT_GRADIENT_COLOR2_OKLCH,
      color3: DEFAULT_GRADIENT_COLOR3_OKLCH,
      useColor3: false,
      type: 'linear',
      startAngle: 0,
      radialRatio: 100,
    });
  }

  @action handleModuleColorChange(oklchColor: string): void {
    this.qrEditor.updateModule({ color: oklchColor });

    if (!this.showFinderColors) {
      this.qrEditor.updateFinder({
        innerColor: oklchColor,
        outerColor: oklchColor,
        useCustomColor: false,
      });
    }
  }

  @action handleFinderColorInnerChange(oklchColor: string): void {
    this.qrEditor.updateFinder({
      innerColor: oklchColor,
      useCustomColor: true,
    });
  }

  @action handleFinderColorOuterChange(oklchColor: string): void {
    this.qrEditor.updateFinder({
      outerColor: oklchColor,
      useCustomColor: true,
    });
  }

  @action handleResetModuleColor(): void {
    this.qrEditor.updateModule({ color: DEFAULT_MODULE_COLOR_OKLCH });
  }

  @action handleBgColorInputChange(oklchColor: string): void {
    this.qrEditor.updateBackground({ color: oklchColor });
  }

  @action handleResetBgColor(): void {
    this.qrEditor.updateBackground({ color: DEFAULT_BG_COLOR_OKLCH });
  }

  @action handleResetFinderColorInner(): void {
    this.qrEditor.updateFinder({ innerColor: DEFAULT_FINDER_COLOR_OKLCH });
  }

  @action handleResetFinderColorOuter(): void {
    this.qrEditor.updateFinder({ outerColor: DEFAULT_FINDER_COLOR_OKLCH });
  }

  @action toggleFinderColors(event: Event): void {
    const target = event.target as HTMLInputElement;
    const checked = target.checked;

    if (!checked) {
      const moduleColor = this.moduleColor;
      this.qrEditor.updateFinder({
        innerColor: moduleColor,
        outerColor: moduleColor,
        useCustomColor: false,
      });
    } else {
      this.qrEditor.updateFinder({
        innerColor: this.finderColorInner,
        outerColor: this.finderColorOuter,
        useCustomColor: true,
      });
    }
  }

  <template>
    <div class={{this.cn.root}}>
      <div class={{this.cn.section}}>
        <div class={{this.cn.sectionHeader}}>
          <BstLabelMedium>{{t "design.color"}}</BstLabelMedium>
          <div class={{this.cn.sectionHeaderGroup}}>
            <BstCheckbox
              @labelPlacement="left"
              @checked={{this.showFinderColors}}
              @onChange={{this.toggleFinderColors}}
            >
              {{t "design.finderColors"}}
            </BstCheckbox>
          </div>
        </div>
        <div class={{this.cn.colors}}>
          <div class={{this.cn.colorRow}}>
            <GradientPicker
              @color={{this.moduleColor}}
              @onColorUpdate={{this.handleModuleColorChange}}
              @onColorReset={{this.handleResetModuleColor}}
              @gradient={{this.gradient}}
              @onGradientUpdate={{this.handleGradientUpdate}}
              @onGradientReset={{this.handleGradientReset}}
              @mode={{this.colorType}}
              @onModeChange={{this.handleColorTypeChange}}
              @label={{t "design.moduleColor"}}
            />
            <ColorPicker
              @value={{this.bgColor}}
              @onUpdate={{this.handleBgColorInputChange}}
              @onReset={{this.handleResetBgColor}}
              @allowNone={{true}}
              @label={{t "design.background"}}
            />

            {{#if this.showFinderColors}}
              <div class={{this.cn.finderColors}}>
                <ColorPicker
                  @value={{this.finderColorOuter}}
                  @onUpdate={{this.handleFinderColorOuterChange}}
                  @onReset={{this.handleResetFinderColorOuter}}
                  @label={{t "design.outerColor"}}
                />
                <ColorPicker
                  @value={{this.finderColorInner}}
                  @onUpdate={{this.handleFinderColorInnerChange}}
                  @onReset={{this.handleResetFinderColorInner}}
                  @label={{t "design.innerColor"}}
                />
              </div>
            {{/if}}
          </div>
        </div>
      </div>

      <div class={{this.cn.section}}>
        <div class={{this.cn.sectionHeader}}>
          <BstLabelMedium>{{t "design.finderPatterns"}}</BstLabelMedium>
          <div class={{this.cn.sectionHeaderGroup}}>
            <BstCheckbox
              @labelPlacement="left"
              @checked={{this.individualFindersEnabled}}
              @onChange={{this.toggleIndividualFinders}}
            >
              {{t "design.individual"}}
            </BstCheckbox>
          </div>
        </div>

        {{#if this.individualFindersEnabled}}
          <BstSegmentedControl
            @activeKey={{this.activeFinderPosition}}
            @onChange={{this.setActiveFinderPosition}}
            @size="small"
            @fill="fixed"
            @width="100%"
            aria-label={{t "design.activeFinder"}}
            as |group|
          >
            <BstSegment
              @group={{group}}
              @key="topLeft"
              @label={{t "design.topLeft"}}
            >
              <:artwork>
                <BstIconArrowUpLeft @size="16px" />
              </:artwork>
            </BstSegment>
            <BstSegment
              @group={{group}}
              @key="topRight"
              @label={{t "design.topRight"}}
            >
              <:artwork>
                <BstIconArrowUpRight @size="16px" />
              </:artwork>
            </BstSegment>
            <BstSegment
              @group={{group}}
              @key="bottomLeft"
              @label={{t "design.bottomLeft"}}
            >
              <:artwork>
                <BstIconArrowDownLeft @size="16px" />
              </:artwork>
            </BstSegment>
          </BstSegmentedControl>
        {{/if}}

        <div class={{this.cn.shapes}}>
          {{#each this.finderShapes as |shape|}}
            <ShapeButton
              @icon={{this.finderIcon shape}}
              @label={{this.finderLabel shape}}
              @selected={{eq this.finderGridSelected shape}}
              @onClick={{fn this.selectFinderShapeUnified shape}}
              @size={{28}}
            />
          {{/each}}
        </div>

        <SavedMarkers
          @onSelect={{this.selectFinderMarker}}
          @activePattern={{this.activeFinderPattern}}
          @onNewMarker={{this.openMarkerEditor}}
        />
      </div>

      <div class={{this.cn.section}}>
        <BstLabelMedium>{{t "design.modules"}}</BstLabelMedium>
        <div class={{this.cn.shapes}}>
          {{#each this.moduleShapes as |module|}}
            <ShapeButton
              @icon={{this.moduleIcon module}}
              @label={{this.moduleLabel module}}
              @selected={{eq this.currentModuleShapeValue module}}
              @onClick={{fn this.selectModuleShape module}}
              @size={{28}}
            />
          {{/each}}
        </div>
      </div>
    </div>
  </template>
}
