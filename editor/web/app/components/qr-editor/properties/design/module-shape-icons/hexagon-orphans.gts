import Component from '@glimmer/component';

interface ModuleShapeIconSignature {
  Args: { size?: number };
  Element: SVGElement;
}

export default class HexagonOrphansIcon extends Component<ModuleShapeIconSignature> {
  get iconSize(): number { return this.args.size ?? 32; }

  <template>
    <svg
      ...attributes
      width={{this.iconSize}}
      height={{this.iconSize}}
      viewBox="0 0 48 48"
      fill="none"
      xmlns="http://www.w3.org/2000/svg"
    >
      <polygon
        points="17.91 3.13 7.09 3.13 1.68 12.5 7.09 21.87 17.91 21.87 23.32 12.5 17.91 3.13"
        fill="currentColor"
      />
      <polygon
        points="17.91 26.13 7.09 26.13 1.68 35.5 7.09 44.87 17.91 44.87 23.32 35.5 17.91 26.13"
        fill="currentColor"
      />
      <polygon
        points="40.91 16.13 30.09 16.13 24.68 25.5 30.09 34.87 40.91 34.87 46.32 25.5 40.91 16.13"
        fill="currentColor"
      />
    </svg>
  </template>
}
