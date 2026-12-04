export const rgbaToOklch = (rgbaString: string): string => {
  console.log(rgbaString);

  const match = rgbaString.match(
    /rgba?\((\d+),\s*(\d+),\s*(\d+)(?:,\s*([\d.]+))?\)/
  );

  if (!match) {
    throw new Error(
      "Invalid RGBA string format. Expected 'rgba(r, g, b, a)' or 'rgb(r, g, b)'."
    );
  }

  const r_srgb = parseInt(match[1]!, 10) / 255;
  const g_srgb = parseInt(match[2]!, 10) / 255;
  const b_srgb = parseInt(match[3]!, 10) / 255;
  const alpha = match[4] !== undefined ? parseFloat(match[4]) : 1.0;

  const srgbToLinear = (c: number): number => {
    return c <= 0.04045 ? c / 12.92 : ((c + 0.055) / 1.055) ** 2.4;
  };

  const r_lin = srgbToLinear(r_srgb);
  const g_lin = srgbToLinear(g_srgb);
  const b_lin = srgbToLinear(b_srgb);

  const l_lms =
    0.4122214708 * r_lin + 0.5363325363 * g_lin + 0.0514459929 * b_lin;
  const m_lms =
    0.2119034982 * r_lin + 0.6806995451 * g_lin + 0.1073969566 * b_lin;
  const s_lms =
    0.0883024619 * r_lin + 0.2817188376 * g_lin + 0.6299787005 * b_lin;

  const l_ = Math.cbrt(l_lms);
  const m_ = Math.cbrt(m_lms);
  const s_ = Math.cbrt(s_lms);

  const l_oklab = 0.2104542553 * l_ + 0.793617785 * m_ - 0.0040720468 * s_;
  const a_oklab = 1.9779984951 * l_ - 2.428592205 * m_ + 0.4505937099 * s_;
  const b_oklab = 0.0259040371 * l_ + 0.7827717662 * m_ - 0.808675766 * s_;
  const c_oklch = Math.sqrt(a_oklab * a_oklab + b_oklab * b_oklab);

  let h_oklch = Math.atan2(b_oklab, a_oklab) * (180 / Math.PI);

  if (h_oklch < 0) {
    h_oklch += 360;
  }

  if (c_oklch < 0.00001) {
    h_oklch = 0;
  }

  const l_str = (l_oklab * 100).toFixed(1);
  const c_str = c_oklch.toFixed(3);
  const h_str = h_oklch.toFixed(1);

  const alpha_formatted = parseFloat(alpha.toFixed(2));

  if (alpha_formatted === 1) {
    return `oklch(${l_str}% ${c_str} ${h_str})`;
  } else {
    return `oklch(${l_str}% ${c_str} ${h_str} / ${alpha.toFixed(2)})`;
  }
};
