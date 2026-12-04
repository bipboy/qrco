import { colors } from "@bipboys/basestrom/themes/vars.stylex";
import * as stylex from "@stylexjs/stylex";

export const styles = stylex.create({
	wrapper: {
		width: "100%",
	},

	footer: {
		display: "flex",
		flexWrap: "wrap",
		alignItems: "center",
		justifyContent: "space-between",
		columnGap: "1.5rem",
		rowGap: "0.5rem",
		paddingTop: "2rem",
		paddingBottom: "2rem",
		paddingLeft: "1rem",
		paddingRight: "1rem",
		backgroundColor: colors.backgroundPrimary,
		borderTopWidth: "2px",
		borderTopStyle: "solid",
		borderTopColor: colors.borderOpaque,
	},

	copyright: {
		color: colors.contentOnColorInverse,
		margin: 0,
	},

	copyrightOnDark: {
		color: colors.contentOnColorInverse,
	},

	nav: {
		display: "flex",
		flexWrap: "wrap",
		alignItems: "center",
		columnGap: "1rem",
		rowGap: "0.25rem",
	},

	navLink: {
		display: "inline-flex",
		alignItems: "center",
		gap: "0.375rem",
		fontSize: "0.775rem",
	},

	navLinkOnDark: {
		color: colors.contentOnColorInverse,
	},
});

export const cn = {
	wrapper: stylex.props(styles.wrapper).className,
	footer: stylex.props(styles.footer).className,
	nav: stylex.props(styles.nav).className,
};

export const o = {
	copyright: { root: styles.copyright },
	navLink: { root: styles.navLink },
	// Dark surface variants - composed at build time so we hand the
	// component a single override object to pass through.
	copyrightOnDark: {
		root: [styles.copyright, styles.copyrightOnDark],
	},
	navLinkOnDark: {
		root: [styles.navLink, styles.navLinkOnDark],
	},
} as const;
