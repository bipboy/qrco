import Component from '@glimmer/component';

interface ModuleShapeIconSignature {
  Args: { size?: number };
  Element: SVGElement;
}

export default class PentagonOrphansIcon extends Component<ModuleShapeIconSignature> {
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
        points="12.5 1.68 2.21 9.16 6.14 21.26 18.86 21.26 22.79 9.16 12.5 1.68"
        fill="currentColor"
      />
      <polygon
        points="12.5 24.68 2.21 32.16 6.14 44.26 18.86 44.26 22.79 32.16 12.5 24.68"
        fill="currentColor"
      />
      <polygon
        points="35.5 14.68 25.21 22.16 29.14 34.26 41.86 34.26 45.79 22.16 35.5 14.68"
        fill="currentColor"
      />
    </svg>
  </template>
}
