import { contentList } from 'showcase/types/qr-editor';
import { type ContentComponent, contentSchemas } from './content-schemas';

export type ValidationResult = {
  valid: boolean;
  errors?: Record<string, string> | null;
};

/**
 * Unified content validation using Zod schemas
 * Removes async HTTP checks for better UX
 */
export async function validateContentForGeneration(
  currentContentId: string | null,
  contentData: Record<string, unknown>
): Promise<ValidationResult> {
  if (!currentContentId) {
    return { valid: false, errors: { _global: 'validation.noContent' } };
  }

  const contentItem = contentList.find((c) => c.id === currentContentId);
  const data = contentData[currentContentId] as Record<string, unknown>;

  if (!contentItem) {
    return { valid: false, errors: { _global: 'validation.unknownContent' } };
  }

  if (!data) {
    return {
      valid: false,
      errors: { _global: 'validation.noData' },
    };
  }

  const componentType = contentItem.component as ContentComponent;
  const schema = contentSchemas[componentType];

  if (!schema) {
    console.warn(`No schema found for component: ${componentType}`);
    return {
      valid: false,
      errors: { _global: 'validation.unsupportedContent' },
    };
  }

  const result = schema.safeParse(data);

  if (result.success) {
    return { valid: true };
  }

  const errors: Record<string, string> = {};

  result.error.issues.forEach((issue: any) => {
    const path = issue.path.length > 0 ? issue.path[0].toString() : '_global';
    errors[path] = issue.message ?? 'validation.invalid';
  });

  return { valid: false, errors };
}
