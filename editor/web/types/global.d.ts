import "@glint/ember-tsc/types";

import type BasestromRegistry from "@bipboys/basestrom/template-registry";
import type { TemplateFactory } from "ember-cli-htmlbars";
import type PageTitle from "ember-page-title/template-registry";
import type EmberTruthRegistry from "ember-truth-helpers/template-registry";
import type TemplateRegistry from "./template-registry";

declare module "@glint/ember-tsc/types" {
	export default interface Registry
		extends BasestromRegistry,
			EmberTruthRegistry,
			TemplateFactory,
			PageTitle,
			TemplateRegistry {}
}
