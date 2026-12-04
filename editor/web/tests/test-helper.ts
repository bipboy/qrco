import { setApplication } from "@ember/test-helpers";
import { start as qunitStart, setupEmberOnerrorValidation } from "ember-qunit";
import * as QUnit from "qunit";
import { setup } from "qunit-dom";
import Application from "showcase/app";
import config from "showcase/config/environment";

export function start() {
	setApplication(Application.create(config.APP));

	setup(QUnit.assert);
	setupEmberOnerrorValidation();

	// Increase timeout for property-based tests running many iterations
	QUnit.config.testTimeout = 60_000;

	qunitStart();
}
