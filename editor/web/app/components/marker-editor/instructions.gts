import { BstLabelMedium, BstParagraphSmall } from '@bipboys/basestrom';
import Component from '@glimmer/component';
import { t } from 'ember-intl';
import './instructions.css';

export default class MarkerInstructions extends Component {
  <template>
    <div class="marker-instructions">
      <div class="marker-instructions__block">
        <BstLabelMedium>{{t
            "marker.instructions.upload.title"
          }}</BstLabelMedium>

        <BstParagraphSmall>
          {{t "marker.instructions.upload.body"}}
        </BstParagraphSmall>
      </div>

      <div class="marker-instructions__block">
        <BstLabelMedium>{{t "marker.instructions.place.title"}}</BstLabelMedium>
        <BstParagraphSmall>
          {{t "marker.instructions.place.body"}}
        </BstParagraphSmall>
      </div>

      <div class="marker-instructions__block">
        <BstLabelMedium>{{t "marker.instructions.check.title"}}</BstLabelMedium>
        <BstParagraphSmall>
          {{t "marker.instructions.check.body"}}
        </BstParagraphSmall>
      </div>

      <div class="marker-instructions__block">
        <BstLabelMedium>{{t "marker.instructions.save.title"}}</BstLabelMedium>
        <BstParagraphSmall>
          {{t "marker.instructions.save.body"}}
        </BstParagraphSmall>
      </div>
    </div>
  </template>
}
