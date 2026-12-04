import Component from '@glimmer/component';

interface FinderShapeIconSignature {
  Args: { size?: number };
  Element: SVGElement;
}

export default class OctagonIcon extends Component<FinderShapeIconSignature> {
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
        points="28.14 14 19.86 14 14 19.86 14 28.14 19.86 34 28.14 34 34 28.14 34 19.86 28.14 14"
        fill="currentColor"
      />
      <polygon
        points="32.04 4.6 15.96 4.6 4.6 15.96 4.6 32.04 15.96 43.4 32.04 43.4 43.4 32.04 43.4 15.96 32.04 4.6"
        fill="none"
        stroke="currentColor"
        stroke-miterlimit="10"
        stroke-width="6px"
      />
    </svg>
  </template>
}
