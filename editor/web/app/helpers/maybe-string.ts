export default function maybeString(value: unknown): string {
  return value ? String(value) : '';
}
