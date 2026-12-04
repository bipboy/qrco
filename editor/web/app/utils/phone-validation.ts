import { z } from 'zod';

export const phoneSchema = z
  .string('validation.phone.string')
  .regex(
    /^(\+7|7|\+7\s?\(\d{3}\)|\+7\(\d{3}\)\s?|\+7\s?\d{3}|7\s?\d{3})[\s-]?\d{3}[\s-]?\d{2}[\s-]?\d{2}$/,
    'validation.phone.format'
  )
  .min(11, 'validation.phone.digits');

export function formatPhoneNumber(value: string): string {
  const digits = value.replace(/\D/g, '');
  if (digits.length === 0) return '';
  let normalized = digits;
  if (!normalized.startsWith('7')) {
    normalized = '7' + normalized;
  }
  const cleaned = normalized.slice(0, 11);
  if (cleaned.length <= 1) return '+7';
  if (cleaned.length <= 4) return `+${cleaned}`;
  if (cleaned.length <= 7)
    return `+${cleaned.slice(0, 1)} (${cleaned.slice(1)}`;
  if (cleaned.length <= 10)
    return `+${cleaned.slice(0, 1)} (${cleaned.slice(1, 4)}) ${cleaned.slice(4)}`;
  return `+${cleaned.slice(0, 1)} (${cleaned.slice(1, 4)}) ${cleaned.slice(4, 7)}-${cleaned.slice(7, 9)}-${cleaned.slice(9, 11)}`;
}

export function validatePhone(phone: string): string | null {
  const result = phoneSchema.safeParse(phone);
  if (result.success) {
    return null;
  }
  const tree = z.treeifyError(result.error);
  return tree.errors?.[0] || null;
}
