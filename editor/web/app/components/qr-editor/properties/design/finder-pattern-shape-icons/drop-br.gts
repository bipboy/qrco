import Component from '@glimmer/component';

interface FinderShapeIconSignature {
  Args: { size?: number };
  Element: SVGElement;
}

// Drop BR: corners (20, 20, 0, 20) - sharp bottom-right corner
export default class DropBRIcon extends Component<FinderShapeIconSignature> {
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
        d="M14,3 C7.92,3 3,7.92 3,14 L3,34 C3,40.08 7.92,45 14,45 L45,45 L45,14 C45,7.92 40.08,3 34,3 L14,3 Z"
        fill="none"
        stroke="currentColor"
        stroke-width="6"
      />
      <path
        d="M20,14 C16.69,14 14,16.69 14,20 L14,27 C14,30.31 16.69,33 20,33 L33,33 L33,20 C33,16.69 30.31,14 27,14 L20,14 Z"
        fill="currentColor"
      />
    </svg>
  </template>
}
