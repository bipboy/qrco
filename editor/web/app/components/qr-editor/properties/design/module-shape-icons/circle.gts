import Component from '@glimmer/component';

interface ModuleShapeIconSignature {
  Args: { size?: number };
  Element: SVGElement;
}

export default class CircleIcon extends Component<ModuleShapeIconSignature> {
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
      <circle fill="currentColor" cx="24" cy="24" r="21" />
    </svg>
  </template>
}
