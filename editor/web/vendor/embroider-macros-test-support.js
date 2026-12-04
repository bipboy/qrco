// Restores the @embroider/macros test-support runtime shim.
//
// Why this file exists here (and not only inside @embroider/macros):
// @embroider/macros@1.21 is a v2 addon. Its `included()` hook still calls
// `appInstance.import('vendor/embroider-macros-test-support.js', { type: 'test' })`,
// which makes @embroider/compat list this path in the synthesized-vendor
// package's `implicit-test-scripts`. But because the addon is v2 it has no
// classic `treeForVendor`, so the file itself is never funneled into the
// synthesized vendor tree. When Vite's dep optimizer scans `tests/index.html`,
// Embroider's virtual `test-support.js` does `resolve.sync` on this path and
// crashes with MODULE_NOT_FOUND.
//
// Placing the file in the app's own `vendor/` dir lets @embroider/compat's
// `combinedVendor()` funnel it into the synthesized-vendor package, satisfying
// the resolve. Contents mirror
// @embroider/macros/src/vendor/embroider-macros-test-support.js.
(function () {
	var key = "_embroider_macros_runtime_config";
	if (!window[key]) {
		window[key] = [];
	}
	window[key].push(function (m) {
		m.setGlobalConfig(
			"@embroider/macros",
			Object.assign({}, m.getGlobalConfig()["@embroider/macros"], {
				isTesting: true,
			}),
		);
	});
})();
