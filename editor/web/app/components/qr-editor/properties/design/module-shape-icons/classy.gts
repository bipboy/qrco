import Component from '@glimmer/component';

interface ModuleShapeIconSignature {
  Args: { size?: number };
  Element: SVGElement;
}

export default class ClassyIcon extends Component<ModuleShapeIconSignature> {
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
      {{! Leaf: top-left and bottom-right corners rounded, the other two sharp }}
      <path
        fill="currentColor"
        d="M3,21 A18,18 0 0 1 21,3 L45,3 L45,27 A18,18 0 0 1 27,45 L3,45 Z"
      />
    </svg>
  </template>
}
