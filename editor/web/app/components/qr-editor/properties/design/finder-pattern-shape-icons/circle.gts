import Component from '@glimmer/component';

interface FinderShapeIconSignature {
  Args: { size?: number };
  Element: SVGElement;
}

export default class CircleIcon extends Component<FinderShapeIconSignature> {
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
      <g>
        <path
          d="M24,9c8.27,0,15,6.73,15,15s-6.73,15-15,15-15-6.73-15-15,6.73-15,15-15M24,3h0C12.4,3,3,12.4,3,24h0c0,11.6,9.4,21,21,21h0c11.6,0,21-9.4,21-21h0c0-11.6-9.4-21-21-21h0Z"
          fill="currentColor"
        />
      </g>
      <rect
        x="14"
        y="14"
        width="20"
        height="20"
        rx="10"
        ry="10"
        fill="currentColor"
      />
    </svg>
  </template>
}
