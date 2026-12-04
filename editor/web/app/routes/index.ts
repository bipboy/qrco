import Route from "@ember/routing/route";
import { service } from "@ember/service";
import type QrEditorService from "showcase/services/qr-editor";

export default class IndexRoute extends Route {
  @service("qr-editor") declare qrEditor: QrEditorService;

  /**
   * Every visit starts a new local editing session.
   */
  activate(): void {
    this.qrEditor.resetForCreate();
  }
}
