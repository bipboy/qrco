import { BstButton, BstLabelSmall, BstSlider } from '@bipboys/basestrom';
import { array } from '@ember/helper';
import { on } from '@ember/modifier';
import { action } from '@ember/object';
import { service } from '@ember/service';
import Component from '@glimmer/component';
import { t } from 'ember-intl';
import type MarkerEditorService from 'showcase/services/marker-editor';
import {
  degreesToRotation,
  type MarkerTransform,
  OFFSET_PERCENT,
  offsetToPercent,
  percentToOffset,
  percentToScale,
  ROTATION_DEGREES,
  rotationToDegrees,
  SCALE_PERCENT,
  scaleToPercent,
} from 'showcase/utils/marker-transform';
import './controls.css';

/**
 * Placement controls. Everything the user touches is in plain whole units -
 * percent for offset/scale, degrees for rotation - with firm steps; the raw
 * unit-box / radian transform stays an implementation detail. Each change snaps
 * to the step (see `marker-transform`) so stored values never drift into long
 * floats. Flip toggles mirror the artwork in place. Changes hand the recomposed
 * transform to the service, which re-classifies for the live preview.
 */
export default class MarkerControls extends Component {
  @service('marker-editor') declare markerEditor: MarkerEditorService;

  offset = OFFSET_PERCENT;
  scale = SCALE_PERCENT;
  rotation = ROTATION_DEGREES;

  private patch(updates: Partial<MarkerTransform>): void {
    this.markerEditor.setTransform({
      ...this.markerEditor.transform,
      ...updates,
    });
  }

  get t(): MarkerTransform {
    return this.markerEditor.transform;
  }

  // Display values, always whole numbers.
  get offsetXPercent(): number {
    return offsetToPercent(this.t.tx);
  }
  get offsetYPercent(): number {
    return offsetToPercent(this.t.ty);
  }
  get scaleXPercent(): number {
    return scaleToPercent(this.t.scaleX);
  }
  get scaleYPercent(): number {
    return scaleToPercent(this.t.scaleY);
  }
  get rotationDegrees(): number {
    return rotationToDegrees(this.t.rotation);
  }

  @action updateOffsetX({ value }: { value: number[] }): void {
    this.patch({ tx: percentToOffset(value[0] ?? 0) });
  }
  @action updateOffsetY({ value }: { value: number[] }): void {
    this.patch({ ty: percentToOffset(value[0] ?? 0) });
  }
  @action updateScaleX({ value }: { value: number[] }): void {
    this.patch({ scaleX: percentToScale(value[0] ?? 100) });
  }
  @action updateScaleY({ value }: { value: number[] }): void {
    this.patch({ scaleY: percentToScale(value[0] ?? 100) });
  }
  @action updateRotation({ value }: { value: number[] }): void {
    this.patch({ rotation: degreesToRotation(value[0] ?? 0) });
  }

  @action toggleFlipX(): void {
    this.patch({ flipX: !this.t.flipX });
  }
  @action toggleFlipY(): void {
    this.patch({ flipY: !this.t.flipY });
  }

  <template>
    <div class="marker-controls">
      <div class="marker-controls__row">
        <div class="marker-controls__head">
          <BstLabelSmall>{{t "marker.control.offsetX"}}</BstLabelSmall>
          <BstLabelSmall
            class="marker-controls__value"
          >{{this.offsetXPercent}}%</BstLabelSmall>
        </div>
        <BstSlider
          @value={{array this.offsetXPercent}}
          @onChange={{this.updateOffsetX}}
          @min={{this.offset.min}}
          @max={{this.offset.max}}
          @step={{this.offset.step}}
        />
      </div>

      <div class="marker-controls__row">
        <div class="marker-controls__head">
          <BstLabelSmall>{{t "marker.control.offsetY"}}</BstLabelSmall>
          <BstLabelSmall
            class="marker-controls__value"
          >{{this.offsetYPercent}}%</BstLabelSmall>
        </div>
        <BstSlider
          @value={{array this.offsetYPercent}}
          @onChange={{this.updateOffsetY}}
          @min={{this.offset.min}}
          @max={{this.offset.max}}
          @step={{this.offset.step}}
        />
      </div>

      <div class="marker-controls__row">
        <div class="marker-controls__head">
          <BstLabelSmall>{{t "marker.control.width"}}</BstLabelSmall>
          <BstLabelSmall
            class="marker-controls__value"
          >{{this.scaleXPercent}}%</BstLabelSmall>
        </div>
        <BstSlider
          @value={{array this.scaleXPercent}}
          @onChange={{this.updateScaleX}}
          @min={{this.scale.min}}
          @max={{this.scale.max}}
          @step={{this.scale.step}}
        />
      </div>

      <div class="marker-controls__row">
        <div class="marker-controls__head">
          <BstLabelSmall>{{t "marker.control.height"}}</BstLabelSmall>
          <BstLabelSmall
            class="marker-controls__value"
          >{{this.scaleYPercent}}%</BstLabelSmall>
        </div>
        <BstSlider
          @value={{array this.scaleYPercent}}
          @onChange={{this.updateScaleY}}
          @min={{this.scale.min}}
          @max={{this.scale.max}}
          @step={{this.scale.step}}
        />
      </div>

      <div class="marker-controls__row">
        <div class="marker-controls__head">
          <BstLabelSmall>{{t "marker.control.rotation"}}</BstLabelSmall>
          <BstLabelSmall
            class="marker-controls__value"
          >{{this.rotationDegrees}}°</BstLabelSmall>
        </div>
        <BstSlider
          @value={{array this.rotationDegrees}}
          @onChange={{this.updateRotation}}
          @min={{this.rotation.min}}
          @max={{this.rotation.max}}
          @step={{this.rotation.step}}
        />
      </div>

      <div class="marker-controls__row">
        <div class="marker-controls__head">
          <BstLabelSmall>{{t "marker.control.flip"}}</BstLabelSmall>
        </div>
        <div class="marker-controls__flips">
          <BstButton
            @kind={{if this.t.flipX "primary" "secondary"}}
            @size="small"
            {{on "click" this.toggleFlipX}}
          >
            {{t "marker.control.horizontal"}}
          </BstButton>
          <BstButton
            @kind={{if this.t.flipY "primary" "secondary"}}
            @size="small"
            {{on "click" this.toggleFlipY}}
          >
            {{t "marker.control.vertical"}}
          </BstButton>
        </div>
      </div>
    </div>
  </template>
}
