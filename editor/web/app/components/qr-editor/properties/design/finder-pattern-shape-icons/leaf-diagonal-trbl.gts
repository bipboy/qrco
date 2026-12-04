import Component from '@glimmer/component';

interface FinderShapeIconSignature {
  Args: { size?: number };
  Element: SVGElement;
}

// Leaf diagonal TR+BL: corners (0, 20, 0, 20) - top-right and bottom-left rounded
export default class LeafDiagonalTRBLIcon extends Component<FinderShapeIconSignature> {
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
        d="M3,3 L34,3 C40.08,3 45,7.92 45,14 L45,45 L14,45 C7.92,45 3,40.08 3,34 L3,3 Z"
        fill="none"
        stroke="currentColor"
        stroke-width="6"
      />
      <path
        d="M14,14 L27,14 C30.31,14 33,16.69 33,20 L33,33 L20,33 C16.69,33 14,30.31 14,27 L14,14 Z"
        fill="currentColor"
      />
    </svg>
  </template>
}
