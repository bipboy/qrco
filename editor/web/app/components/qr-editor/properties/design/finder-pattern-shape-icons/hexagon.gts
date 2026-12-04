import Component from '@glimmer/component';

interface FinderShapeIconSignature {
  Args: { size?: number };
  Element: SVGElement;
}

export default class HexagonIcon extends Component<FinderShapeIconSignature> {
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
        points="29.41 14.63 18.59 14.63 13.18 24 18.59 33.37 29.41 33.37 34.82 24 29.41 14.63"
        fill="currentColor"
        {{! rotate 90 }}
        transform="rotate(90 24 24)"
      />
      <polygon
        points="34.5 5.81 13.5 5.81 3 24 13.5 42.19 34.5 42.19 45 24 34.5 5.81"
        fill="none"
        stroke="currentColor"
        stroke-miterlimit="10"
        stroke-width="5px"
        transform="rotate(90 24 24)"
      />
    </svg>
  </template>
}
