import { module, test } from 'qunit';
import english from 'showcase/translations/en-us.json';
import russian from 'showcase/translations/ru-ru.json';
import { textFieldSchema } from 'showcase/utils/content-schemas';

module('Unit: content schemas', () => {
  test('validation issues use keys defined by both locale catalogs', (assert) => {
    const result = textFieldSchema.safeParse({ text: '' });

    assert.false(result.success, 'empty text is rejected');
    if (!result.success) {
      const key = result.error.issues[0]?.message ?? '';
      assert.strictEqual(key, 'validation.required.text');
      assert.ok(Object.hasOwn(english, key), 'English message exists');
      assert.ok(Object.hasOwn(russian, key), 'Russian message exists');
    }
  });
});
