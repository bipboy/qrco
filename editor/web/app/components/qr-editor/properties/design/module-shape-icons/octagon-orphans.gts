import Component from '@glimmer/component';

interface ModuleShapeIconSignature {
  Args: { size?: number };
  Element: SVGElement;
}

export default class OctagonOrphansIcon extends Component<ModuleShapeIconSignature> {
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
        points="16.64 2.5 8.36 2.5 2.5 8.36 2.5 16.64 8.36 22.5 16.64 22.5 22.5 16.64 22.5 8.36 16.64 2.5"
        fill="currentColor"
      />
      <polygon
        points="16.64 25.5 8.36 25.5 2.5 31.36 2.5 39.64 8.36 45.5 16.64 45.5 22.5 39.64 22.5 31.36 16.64 25.5"
        fill="currentColor"
      />
      <polygon
        points="39.64 15.5 31.36 15.5 25.5 21.36 25.5 29.64 31.36 35.5 39.64 35.5 45.5 29.64 45.5 21.36 39.64 15.5"
        fill="currentColor"
      />
    </svg>
  </template>
}
