import Component from '@glimmer/component';

interface FinderShapeIconSignature {
  Args: { size?: number };
  Element: SVGElement;
}

// Ticket right: corners (0, 20, 20, 0) - right side rounded
export default class TicketRightIcon extends Component<FinderShapeIconSignature> {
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
      <path
        d="M3,3 L34,3 C40.08,3 45,7.92 45,14 L45,34 C45,40.08 40.08,45 34,45 L3,45 L3,3 Z"
        fill="none"
        stroke="currentColor"
        stroke-width="6"
      />
      <path
        d="M14,14 L27,14 C30.31,14 33,16.69 33,20 L33,27 C33,30.31 30.31,33 27,33 L14,33 L14,14 Z"
        fill="currentColor"
      />
    </svg>
  </template>
}
