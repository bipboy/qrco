import Component from '@glimmer/component';

interface ModuleShapeIconSignature {
  Args: { size?: number };
  Element: SVGElement;
}

export default class SparkleOrphansIcon extends Component<ModuleShapeIconSignature> {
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
        fill="currentColor"
        d="M24,3 L30.7,17.3 L45,24 L30.7,30.7 L24,45 L17.3,30.7 L3,24 L17.3,17.3 Z"
      />
    </svg>
  </template>
}
