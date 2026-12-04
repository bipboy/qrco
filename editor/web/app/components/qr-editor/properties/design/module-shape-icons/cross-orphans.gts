import Component from '@glimmer/component';

interface ModuleShapeIconSignature {
  Args: { size?: number };
  Element: SVGElement;
}

export default class CrossOrphansIcon extends Component<ModuleShapeIconSignature> {
  get iconSize(): number {
    return this.args.size ?? 32;
  }

  <template>
    <svg
      ...attributes
      width={{this.iconSize}}
      height={{this.iconSize}}
      viewBox="0 0 48 48"
      fill="none"
      xmlns="http://www.w3.org/2000/svg"
    >
      <path
        fill="currentColor"
        d="M18,4 L30,4 L30,18 L44,18 L44,30 L30,30 L30,44 L18,44 L18,30 L4,30 L4,18 L18,18 Z"
      />
    </svg>
  </template>
}
