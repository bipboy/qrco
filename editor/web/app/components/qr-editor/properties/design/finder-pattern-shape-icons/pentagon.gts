import Component from '@glimmer/component';

interface FinderShapeIconSignature {
  Args: { size?: number };
  Element: SVGElement;
}

export default class PentagonIcon extends Component<FinderShapeIconSignature> {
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
      <polygon
        points="24 14.21 13.71 21.69 17.64 33.79 30.36 33.79 34.29 21.69 24 14.21"
        fill="currentColor"
      />
      <polygon
        points="24 5.01 4.03 19.52 11.66 42.99 36.34 42.99 43.97 19.52 24 5.01"
        fill="none"
        stroke="currentColor"
        stroke-miterlimit="10"
        stroke-width="6px"
      />
    </svg>
  </template>
}
