import Component from '@glimmer/component';

interface ModuleShapeIconSignature {
  Args: { size?: number };
  Element: SVGElement;
}

export default class HeartOrphansIcon extends Component<ModuleShapeIconSignature> {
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
        d="M24 43 C24 43 6 31 6 18 C6 11 11 7 16 7 C20 7 23 9 24 12 C25 9 28 7 32 7 C37 7 42 11 42 18 C42 31 24 43 24 43 Z"
      />
    </svg>
  </template>
}
