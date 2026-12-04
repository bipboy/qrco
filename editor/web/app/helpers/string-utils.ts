// const short = textEllipsis('a very long text', 10);
// const short = textEllipsis('a very long text', 10, { side: 'start' });
// const short = textEllipsis('a very long text', 10, { textEllipsis: ' END' });

export function stringEllipsis(
  str: string,
  maxLength: number,
  { side = 'end', ellipsis = '...' } = {}
): string {
  if (str?.length > maxLength) {
    switch (side) {
      case 'start':
        return ellipsis + str.slice(-(maxLength - ellipsis.length));
      case 'end':
      default:
        return str.slice(0, maxLength - ellipsis.length) + ellipsis;
    }
  }
  return str;
}

export function stringValue(value: any): string | undefined {
  return value?.toString() ?? undefined;
}
