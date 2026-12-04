import Controller from '@ember/controller';
import { action } from '@ember/object';
import type RouterService from '@ember/routing/router-service';
import { service } from '@ember/service';
import { tracked } from '@glimmer/tracking';

export default class ApplicationController extends Controller {
  @service declare router: RouterService;

  /**
   * The current search query. Set in the route's `beforeModel` hook
   * when transitioning to the `results` route with a query.
   * Used to populate the search input when dry-loading the results route.
   */
  @tracked query: string | undefined;

  /**
   * `index`/`catch-all` only redirect to `editor`
   * inside this app and never render their own template, so the footer
   * just needs to stay hidden on the editor surface (as before).
   */
  protected get standardTemplateIsShown() {
    const routeName = this.router.currentRouteName as string;

    return !routeName.includes('editor');
  }

  protected goToRoute = (route: string) => {
    this.router.transitionTo(route);
  };

  protected isActive = (route: string) => {
    return this.router.currentRouteName === route;
  };

  @action
  protected onSideNaChange() {
    const routeName = this.router.currentRouteName as string;

    console.log('routeName', routeName);
  }
}

declare module '@ember/controller' {
  interface Registry {
  }
}
