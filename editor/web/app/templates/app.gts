import { pageTitle } from 'ember-page-title';
import { t } from 'ember-intl';
import QrEditorPage from 'showcase/components/pages/qrcode/editor';

<template>
  {{pageTitle (t "page.title.editor")}}
  <QrEditorPage />
</template>
