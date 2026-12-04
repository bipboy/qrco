import Component from '@glimmer/component';

interface ModuleShapeIconSignature {
  Args: { size?: number };
  Element: SVGElement;
}

export default class RhombusOrphansIcon extends Component<ModuleShapeIconSignature> {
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
        x="4.85"
        y="4.85"
        width="15.31"
        height="15.31"
        transform="translate(-5.18 12.5) rotate(-45)"
        fill="currentColor"
      />
      <rect
        x="4.85"
        y="27.85"
        width="15.31"
        height="15.31"
        transform="translate(-21.44 19.24) rotate(-45)"
        fill="currentColor"
      />
      <rect
        x="27.85"
        y="17.85"
        width="15.31"
        height="15.31"
        transform="translate(-7.63 32.57) rotate(-45)"
        fill="currentColor"
      />
    </svg>
  </template>
}
