import Component from '@glimmer/component';

interface FinderShapeIconSignature {
  Args: { size?: number };
  Element: SVGElement;
}

export default class RoundedSquareIcon extends Component<FinderShapeIconSignature> {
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
          d="M34.03,9c2.74,0,4.97,2.23,4.97,4.97v20.07c0,2.74-2.23,4.97-4.97,4.97H13.97c-2.74,0-4.97-2.23-4.97-4.97V13.97c0-2.74,2.23-4.97,4.97-4.97h20.07M34.03,3H13.97C7.91,3,3,7.91,3,13.97v20.07c0,6.06,4.91,10.97,10.97,10.97h20.07c6.06,0,10.97-4.91,10.97-10.97V13.97c0-6.06-4.91-10.97-10.97-10.97h0Z"
          fill="currentColor"
        />
      </g>
      <rect
        x="14"
        y="14"
        width="20"
        height="20"
        rx="4.84"
        ry="4.84"
        fill="currentColor"
      />
    </svg>
  </template>
}
