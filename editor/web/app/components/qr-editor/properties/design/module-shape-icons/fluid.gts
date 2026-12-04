import Component from '@glimmer/component';

interface ModuleShapeIconSignature {
  Args: { size?: number };
  Element: SVGElement;
}

export default class FluidIcon extends Component<ModuleShapeIconSignature> {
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
      {{! Rounded "L" blob - convex outer corners and a concave inner fillet }}
      <path
        fill="currentColor"
        d="M14,6 L16,6 Q24,6 24,14 L24,16 Q24,24 32,24 L34,24 Q42,24 42,32 L42,34 Q42,42 34,42 L14,42 Q6,42 6,34 L6,14 Q6,6 14,6 Z"
      />
    </svg>
  </template>
}
