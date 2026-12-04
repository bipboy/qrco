import Component from '@glimmer/component';

interface FinderShapeIconSignature {
  Args: { size?: number };
  Element: SVGElement;
}

export default class HeptagonIcon extends Component<FinderShapeIconSignature> {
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
        points="24 13.71 15.54 17.79 13.45 26.94 19.3 34.29 28.7 34.29 34.55 26.94 32.46 17.79 24 13.71"
        fill="currentColor"
      />
      <polygon
        points="24 4.04 7.58 11.95 3.53 29.71 14.89 43.96 33.11 43.96 44.47 29.71 40.42 11.95 24 4.04"
        fill="none"
        stroke="currentColor"
        stroke-miterlimit="10"
        stroke-width="6px"
      />
    </svg>
  </template>
}
