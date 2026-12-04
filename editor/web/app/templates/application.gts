import BasicDropdownWormhole from 'ember-basic-dropdown/components/basic-dropdown-wormhole';
import { pageTitle } from 'ember-page-title';
import AppHeader from 'showcase/components/ui/app-header/index.gts';
import AppShell from 'showcase/components/ui/app-shell/index.gts';

<template>
  {{pageTitle "Qrco"}}

  <AppShell>
    <:header>
      <AppHeader />
    </:header>

    <:main>
      {{outlet}}
    </:main>

    <:footer>
      {{!-- {{! @glint-ignore: controller is not defined }}
      {{#if @controller.standardTemplateIsShown}}
        <AppFooter />
      {{/if}} --}}
    </:footer>
  </AppShell>

  <BasicDropdownWormhole />
</template>
