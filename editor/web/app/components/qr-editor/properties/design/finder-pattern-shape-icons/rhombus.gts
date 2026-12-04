import Component from '@glimmer/component';

interface FinderShapeIconSignature {
  Args: { size?: number };
  Element: SVGElement;
}

export default class RhombusIcon extends Component<FinderShapeIconSignature> {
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
      <rect
        x="16.93"
        y="16.93"
        width="14.14"
        height="14.14"
        transform="translate(-9.94 24) rotate(-45)"
        fill="currentColor"
      />
      <rect
        x="10.28"
        y="10.56"
        width="26.87"
        height="26.87"
        transform="translate(-10.02 23.8) rotate(-45)"
        fill="none"
        stroke="currentColor"
        stroke-miterlimit="10"
        stroke-width="6px"
      />
    </svg>
  </template>
}
