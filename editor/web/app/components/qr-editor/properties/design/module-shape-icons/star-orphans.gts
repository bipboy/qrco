import Component from '@glimmer/component';

interface ModuleShapeIconSignature {
  Args: { size?: number };
  Element: SVGElement;
}

export default class StarOrphansIcon extends Component<ModuleShapeIconSignature> {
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
        points="15.47 10 23 10.03 17.08 14.68 19.39 21.85 13.13 17.66 7.02 22.06 9.08 14.82 3 10.38 10.53 10.09 12.87 2.94 15.47 10"
        fill="currentColor"
      />
      <polygon
        points="15.47 33 23 33.03 17.08 37.68 19.39 44.85 13.13 40.66 7.02 45.06 9.08 37.82 3 33.38 10.53 33.09 12.87 25.94 15.47 33"
        fill="currentColor"
      />
      <polygon
        points="37.47 22 45 22.03 39.08 26.68 41.39 33.85 35.13 29.66 29.02 34.06 31.08 26.82 25 22.38 32.53 22.09 34.87 14.94 37.47 22"
        fill="currentColor"
      />
    </svg>
  </template>
}
