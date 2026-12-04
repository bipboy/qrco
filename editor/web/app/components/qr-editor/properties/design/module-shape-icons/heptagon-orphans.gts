import Component from '@glimmer/component';

interface ModuleShapeIconSignature {
  Args: { size?: number };
  Element: SVGElement;
}

export default class HeptagonOrphansIcon extends Component<ModuleShapeIconSignature> {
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
        points="12.5 1.68 4.04 5.75 1.95 14.91 7.8 22.25 17.2 22.25 23.05 14.91 20.96 5.75 12.5 1.68"
        fill="currentColor"
      />
      <polygon
        points="12.5 24.68 4.04 28.75 1.95 37.91 7.8 45.25 17.2 45.25 23.05 37.91 20.96 28.75 12.5 24.68"
        fill="currentColor"
      />
      <polygon
        points="35.5 14.68 27.04 18.75 24.95 27.91 30.8 35.25 40.2 35.25 46.05 27.91 43.96 18.75 35.5 14.68"
        fill="currentColor"
      />
    </svg>
  </template>
}
