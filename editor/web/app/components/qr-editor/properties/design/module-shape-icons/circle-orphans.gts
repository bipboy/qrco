import Component from '@glimmer/component';

interface ModuleShapeIconSignature {
  Args: { size?: number };
  Element: SVGElement;
}

export default class CircleOrphansIcon extends Component<ModuleShapeIconSignature> {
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
        x="3"
        y="3"
        width="12"
        height="12"
        rx="6"
        ry="6"
        fill="currentColor"
      />
      <rect
        x="3"
        y="18"
        width="12"
        height="12"
        rx="6"
        ry="6"
        fill="currentColor"
      />
      <rect
        x="3"
        y="33"
        width="12"
        height="12"
        rx="6"
        ry="6"
        fill="currentColor"
      />
      <rect
        x="18"
        y="11"
        width="12"
        height="12"
        rx="6"
        ry="6"
        fill="currentColor"
      />
      <rect
        x="18"
        y="27"
        width="12"
        height="12"
        rx="6"
        ry="6"
        fill="currentColor"
      />
      <rect
        x="33"
        y="3"
        width="12"
        height="12"
        rx="6"
        ry="6"
        fill="currentColor"
      />
      <rect
        x="33"
        y="20"
        width="12"
        height="12"
        rx="6"
        ry="6"
        fill="currentColor"
      />
    </svg>
  </template>
}
