import Component from '@glimmer/component';

interface ModuleShapeIconSignature {
  Args: { size?: number };
  Element: SVGElement;
}

export default class SquircleIcon extends Component<ModuleShapeIconSignature> {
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
        d="M45,24 L44.2,37 L41.7,41.7 L37,44.2 L24,45 L11,44.2 L6.3,41.7 L3.8,37 L3,24 L3.8,11 L6.3,6.3 L11,3.8 L24,3 L37,3.8 L41.7,6.3 L44.2,11 Z"
      />
    </svg>
  </template>
}
