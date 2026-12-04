import Component from '@glimmer/component';

interface ModuleShapeIconSignature {
  Args: { size?: number };
  Element: SVGElement;
}

export default class RoundedSquareVBarIcon extends Component<ModuleShapeIconSignature> {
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
        x="4.5"
        y="17.5"
        width="6"
        height="28"
        rx="3"
        ry="3"
        fill="currentColor"
      />
      <rect
        x="15.5"
        y="2.5"
        width="6"
        height="20"
        rx="3"
        ry="3"
        fill="currentColor"
      />
      <rect
        x="26.5"
        y="5.5"
        width="6"
        height="40"
        rx="3"
        ry="3"
        fill="currentColor"
      />
      <rect
        x="15.5"
        y="26.5"
        width="6"
        height="14"
        rx="3"
        ry="3"
        fill="currentColor"
      />
      <rect
        x="37.5"
        y="31.5"
        width="6"
        height="14"
        rx="3"
        ry="3"
        fill="currentColor"
      />
      <rect
        x="37.5"
        y="2.5"
        width="6"
        height="32"
        rx="3"
        ry="3"
        fill="currentColor"
      />
      <rect
        x="4.5"
        y="2.5"
        width="6"
        height="11"
        rx="3"
        ry="3"
        fill="currentColor"
      />
    </svg>
  </template>
}
