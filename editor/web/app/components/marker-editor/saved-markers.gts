import {
  BstButton,
  BstIconDeleteAlt,
  BstIconEdit,
  BstIconHide,
  BstLabelMedium,
  BstParagraphSmall,
} from '@bipboys/basestrom';
import { fn } from '@ember/helper';
import { on } from '@ember/modifier';
import { action } from '@ember/object';
import { service } from '@ember/service';
import { htmlSafe } from '@ember/template';
import Component from '@glimmer/component';
import { t } from 'ember-intl';
import type MarkerEditorService from 'showcase/services/marker-editor';
import type MarkerLibraryService from 'showcase/services/marker-library';
import type QrEditorService from 'showcase/services/qr-editor';
import {
  customFinderPatternsEqual,
  type CustomFinderPattern,
  type MarkerAsset,
} from 'showcase/types/marker-editor';
import { markerPatternSvg } from 'showcase/utils/marker-preview';
import { cn, itemClass } from './saved-markers.stylex';

type SafeString = ReturnType<typeof htmlSafe>;

const PREVIEW_SIZE = 48;
const FRAME_FILL = '#111111';
const EYE_FILL = '#111111';

export interface SavedMarkersSignature {
  Args: {
    onSelect: (pattern: CustomFinderPattern) => void;
    /** The pattern active in the current scope (or null), for highlighting. */
    activePattern: CustomFinderPattern | null;
    onNewMarker: () => void;
  };
  Element: HTMLDivElement;
}

export default class SavedMarkers extends Component<SavedMarkersSignature> {
  @service('marker-library') declare library: MarkerLibraryService;
  @service('marker-editor') declare markerEditor: MarkerEditorService;
  @service('qr-editor') declare qrEditor: QrEditorService;

  get markers(): MarkerAsset[] {
    return this.library.markers;
  }

  preview = (asset: MarkerAsset): SafeString => {
    return htmlSafe(
      markerPatternSvg(asset.pattern, PREVIEW_SIZE, FRAME_FILL, EYE_FILL)
    );
  };

  /**
   * Class for one marker tile. Computed in JS (not the template) so it can read
   * both `asset.pattern` and the tracked `@activePattern` arg in one place; the
   * structural compare highlights the active marker regardless of object
   * identity or whether a `sourceAssetId` was present at assignment time.
   */
  itemClassName = (asset: MarkerAsset): string | undefined => {
    const active = customFinderPatternsEqual(
      asset.pattern,
      this.args.activePattern
    );
    return itemClass(active);
  };

  @action
  select(asset: MarkerAsset): void {
    if (!asset.pattern.sourceAssetId) {
      asset.pattern.sourceAssetId = asset.id;
    }
    this.args.onSelect(asset.pattern);
  }

  @action
  edit(asset: MarkerAsset, event: Event): void {
    event.stopPropagation();
    this.markerEditor.edit(asset);
  }

  @action
  async remove(asset: MarkerAsset, event: Event): Promise<void> {
    event.stopPropagation();
    if (!asset.pattern.sourceAssetId) {
      asset.pattern.sourceAssetId = asset.id;
    }
    this.qrEditor.forgetFinderCustom(asset.pattern);
    await this.library.remove(asset.id);
  }

  <template>
    <div class={{cn.root}}>
      <div class={{cn.header}}>
        <BstLabelMedium>{{t "marker.saved.title"}}</BstLabelMedium>
        <div class={{cn.headerActions}}>
          <BstButton
            @kind="secondary"
            @size="xSmall"
            {{on "click" @onNewMarker}}
          >
            {{t "marker.new"}}
          </BstButton>
        </div>
      </div>

      {{#if this.markers.length}}
        <div class={{cn.list}}>
          {{#each this.markers as |asset|}}
            <div class={{this.itemClassName asset}}>
              <button
                type="button"
                class={{cn.selectButton}}
                title={{asset.name}}
                {{on "click" (fn this.select asset)}}
              >
                <span class={{cn.preview}}>{{this.preview asset}}</span>
              </button>
              <div class={{cn.buttons}}>
                <BstButton
                  @kind="secondary"
                  @size="xSmall"
                  @shape="square"
                  aria-label={{t "marker.action.edit"}}
                  {{on "click" (fn this.edit asset)}}
                >
                  <BstIconEdit @size="16px" />
                </BstButton>
                <BstButton
                  @kind="secondary"
                  @size="xSmall"
                  @shape="square"
                  aria-label={{t "marker.action.delete"}}
                  {{on "click" (fn this.remove asset)}}
                >
                  <BstIconDeleteAlt @size="16px" />
                </BstButton>
              </div>
            </div>
          {{/each}}
        </div>
      {{else}}
        <div class={{cn.empty}}>
          <BstIconHide @size="32px" />
          <BstParagraphSmall>
            {{t "marker.saved.empty"}}
          </BstParagraphSmall>
        </div>
      {{/if}}
    </div>
  </template>
}
