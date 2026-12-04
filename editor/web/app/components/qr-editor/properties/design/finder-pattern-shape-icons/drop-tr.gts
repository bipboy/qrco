import Component from '@glimmer/component';

interface FinderShapeIconSignature {
  Args: { size?: number };
  Element: SVGElement;
}

// Drop TR: corners (20, 0, 20, 20) - sharp top-right corner
export default class DropTRIcon extends Component<FinderShapeIconSignature> {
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
      <path
        d="M14,3 C7.92,3 3,7.92 3,14 L3,34 C3,40.08 7.92,45 14,45 L34,45 C40.08,45 45,40.08 45,34 L45,3 L14,3 Z"
        fill="none"
        stroke="currentColor"
        stroke-width="6"
      />
      <path
        d="M20,14 C16.69,14 14,16.69 14,20 L14,27 C14,30.31 16.69,33 20,33 L27,33 C30.31,33 33,30.31 33,27 L33,14 L20,14 Z"
        fill="currentColor"
      />
    </svg>
  </template>
}
