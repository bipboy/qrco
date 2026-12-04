import type didInsert from "@ember/render-modifiers/modifiers/did-insert";
import type didUpdate from "@ember/render-modifiers/modifiers/did-update";

export default interface TemplateRegistry {
	didInsert: typeof didInsert;
	didUpdate: typeof didUpdate;
}
