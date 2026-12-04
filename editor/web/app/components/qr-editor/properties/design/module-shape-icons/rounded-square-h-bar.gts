import Component from '@glimmer/component';

interface ModuleShapeIconSignature {
  Args: { size?: number };
  Element: SVGElement;
}

export default class RoundedSquareHBarIcon extends Component<ModuleShapeIconSignature> {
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
        x="28.5"
        y="-6.5"
        width="6"
        height="28"
        rx="3"
        ry="3"
        transform="translate(39 -24) rotate(90)"
        fill="currentColor"
      />
      <rect
        x="9.5"
        y="8.5"
        width="6"
        height="20"
        rx="3"
        ry="3"
        transform="translate(31 6) rotate(90)"
        fill="currentColor"
      />
      <rect
        x="22.5"
        y="9.5"
        width="6"
        height="40"
        rx="3"
        ry="3"
        transform="translate(55 4) rotate(90)"
        fill="currentColor"
      />
      <rect
        x="30.5"
        y="11.5"
        width="6"
        height="14"
        rx="3"
        ry="3"
        transform="translate(52 -15) rotate(90)"
        fill="currentColor"
      />
      <rect
        x="35.5"
        y="33.5"
        width="6"
        height="14"
        rx="3"
        ry="3"
        transform="translate(79 2) rotate(90)"
        fill="currentColor"
      />
      <rect
        x="11.5"
        y="28.5"
        width="6"
        height="32"
        rx="3"
        ry="3"
        transform="translate(55 26) rotate(90)"
        fill="currentColor"
      />
      <rect
        x="5"
        y="2"
        width="6"
        height="11"
        rx="3"
        ry="3"
        transform="translate(15.5 -.5) rotate(90)"
        fill="currentColor"
      />
    </svg>
  </template>
}
