import Component from '@glimmer/component';

interface FinderShapeIconSignature {
  Args: { size?: number };
  Element: SVGElement;
}

// Corner TL: only the top-left corner is rounded, the rest are sharp.
export default class CornerTLIcon extends Component<FinderShapeIconSignature> {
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
        d="M14,3 L45,3 L45,45 L3,45 L3,14 C3,7.92 7.92,3 14,3 Z"
        fill="none"
        stroke="currentColor"
        stroke-width="6"
      />
      <path
        d="M20,14 L33,14 L33,33 L14,33 L14,20 C14,16.69 16.69,14 20,14 Z"
        fill="currentColor"
      />
    </svg>
  </template>
}
