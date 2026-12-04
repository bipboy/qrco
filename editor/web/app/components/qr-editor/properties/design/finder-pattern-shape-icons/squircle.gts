import Component from '@glimmer/component';

interface FinderShapeIconSignature {
  Args: { size?: number };
  Element: SVGElement;
}

// Squircle (superellipse, n≈4): smooth continuous-corner square.
export default class SquircleIcon extends Component<FinderShapeIconSignature> {
  get iconSize(): number {
    return this.args.size ?? 32;
  }

  <template>
    <svg
      ...attributes
      width={{this.iconSize}}
      height={{this.iconSize}}
      viewBox="0 0 48 48"
      fill="none"
      xmlns="http://www.w3.org/2000/svg"
    >
      <path
        d="M45,24 L44.2,37 L41.7,41.7 L37,44.2 L24,45 L11,44.2 L6.34,41.7 L3.8,37 L3,24 L3.8,11 L6.34,6.34 L11,3.8 L24,3 L37,3.8 L41.7,6.34 L44.2,11 Z"
        fill="none"
        stroke="currentColor"
        stroke-width="6"
        stroke-linejoin="round"
      />
      <path
        d="M33.5,24 L33.1,29.9 L32,32 L29.9,33.1 L24,33.5 L18.1,33.1 L16,32 L14.9,29.9 L14.5,24 L14.9,18.1 L16,16 L18.1,14.9 L24,14.5 L29.9,14.9 L32,16 L33.1,18.1 Z"
        fill="currentColor"
      />
    </svg>
  </template>
}
