import { setupTest } from 'showcase/tests/helpers';
import { IDENTITY_TRANSFORM } from 'showcase/utils/marker-transform';
import type { MarkerAsset } from 'showcase/types/marker-editor';
import { module, test } from 'qunit';

import type MarkerLibraryService from 'showcase/services/marker-library';

function marker(id: string): MarkerAsset {
  return {
    id,
    name: id,
    svg: '<svg />',
    transform: IDENTITY_TRANSFORM,
    pattern: { frame: [], eye: [] },
    createdAt: 1,
  };
}

module('Unit: marker library', function (hooks) {
  setupTest(hooks);

  test('saving while the initial load is in flight keeps both markers', async function (assert) {
    const library = this.owner.lookup(
      'service:marker-library'
    ) as MarkerLibraryService;
    await library.load();

    const existing = marker('existing');
    const added = marker('added');
    let finishLoad!: () => void;
    const pendingLoad = new Promise<void>((resolve) => {
      finishLoad = resolve;
    });

    library.markers = [];
    library.load = async () => {
      await pendingLoad;
      library.markers = [existing];
    };

    const loading = library.load();
    const saving = library.save(added);
    finishLoad();

    await Promise.all([loading, saving]);

    assert.deepEqual(
      library.markers.map((asset) => asset.id),
      ['added', 'existing']
    );
    await library.remove(added.id);
  });
});
