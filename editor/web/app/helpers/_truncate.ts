import { helper } from "@ember/component/helper";
import { stringEllipsis } from "./string-utils";


export interface TruncateHelperSignature {
	Args: {
		Positional: [string | null | undefined];
		Named: {
			width: number;
		};
	};
	Return: string;
}

const truncateHelper = helper<TruncateHelperSignature>(
	([value]: [string | null | undefined], { width }: { width: number }) => {
		const valueToTruncate = value ?? "";
		return stringEllipsis(valueToTruncate, width) ?? "";
	},
);

export default truncateHelper;

declare module "@glint/ember-tsc/types" {
	export default interface Registry {
		truncate: typeof truncateHelper;
	}
}
