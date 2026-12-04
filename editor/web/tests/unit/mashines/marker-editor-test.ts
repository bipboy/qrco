import { createActor } from 'xstate';
import { module, test } from 'qunit';
import { markerEditorMachine } from 'showcase/mashines/marker-editor';

module('Unit: marker editor machine', function () {
  test('allows saving a placed marker without a scannability result', function (assert) {
    const actor = createActor(markerEditorMachine);
    actor.start();
    actor.send({ type: 'UPLOAD_SVG', svg: '<svg />' });
    actor.send({
      type: 'MARKER_CLASSIFIED',
      pattern: {
        frame: [{ d: 'M0 0Z', fillRule: 'nonZero' }],
        eye: [],
      },
    });

    assert.strictEqual(actor.getSnapshot().context.validation, null);
    actor.send({ type: 'SAVE' });
    assert.strictEqual(actor.getSnapshot().value, 'saving');

    actor.stop();
  });
});
