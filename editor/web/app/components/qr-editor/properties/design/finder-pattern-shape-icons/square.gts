import Component from '@glimmer/component';

interface FinderShapeIconSignature {
  Args: { size?: number };
  Element: SVGElement;
}

export default class SquareIcon extends Component<FinderShapeIconSignature> {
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
        <path d="M39,9v30H9V9h30M45,3H3v42h42V3h0Z" fill="currentColor" />
      </g>
      <rect x="14" y="14" width="20" height="20" fill="currentColor" />
    </svg>
  </template>
}
