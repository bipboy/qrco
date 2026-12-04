import Component from '@glimmer/component';

interface FinderShapeIconSignature {
  Args: { size?: number };
  Element: SVGElement;
}

// Drop BL: corners (20, 20, 20, 0) - sharp bottom-left corner
export default class DropBLIcon extends Component<FinderShapeIconSignature> {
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
        d="M14,3 C7.92,3 3,7.92 3,14 L3,45 L34,45 C40.08,45 45,40.08 45,34 L45,14 C45,7.92 40.08,3 34,3 L14,3 Z"
        fill="none"
        stroke="currentColor"
        stroke-width="6"
      />
      <path
        d="M20,14 C16.69,14 14,16.69 14,20 L14,33 L27,33 C30.31,33 33,30.31 33,27 L33,20 C33,16.69 30.31,14 27,14 L20,14 Z"
        fill="currentColor"
      />
    </svg>
  </template>
}
