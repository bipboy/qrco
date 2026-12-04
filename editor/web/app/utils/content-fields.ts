/**
 * Content field descriptors for displaying saved code data.
 *
 * Maps each content component type to an ordered list of fields with
 * human-readable labels and display hints. Used by code-view to render
 * all stored fields without hardcoded conditionals.
 */

export type ContentFieldDisplay = 'text' | 'link' | 'phone' | 'email' | 'mono';

export interface ContentFieldDescriptor {
  /** Key in the content data object (e.g. "url", "phone", "firstName"). */
  key: string;
  /** Translation key for the displayed field label. */
  label: string;
  /** Display hint for rendering (default: "text"). */
  display?: ContentFieldDisplay;
}

export const contentFieldMap: Record<string, ContentFieldDescriptor[]> = {
  url: [{ key: 'url', label: 'field.value', display: 'link' }],
  text: [{ key: 'text', label: 'field.text' }],
  mail: [
    { key: 'email', label: 'Email', display: 'email' },
    { key: 'subject', label: 'field.subject' },
    { key: 'body', label: 'field.message' },
  ],
  phone: [{ key: 'phone', label: 'field.phone', display: 'phone' }],
  sms: [
    { key: 'phone', label: 'field.phone', display: 'phone' },
    { key: 'message', label: 'field.message' },
  ],
  vcard: [
    { key: 'firstName', label: 'field.firstName' },
    { key: 'lastName', label: 'field.lastName' },
    { key: 'organization', label: 'field.company' },
    { key: 'phone', label: 'field.phone', display: 'phone' },
    { key: 'email', label: 'Email', display: 'email' },
    { key: 'url', label: 'field.website', display: 'link' },
    { key: 'address', label: 'field.address' },
  ],
  geolocation: [
    { key: 'latitude', label: 'field.latitude', display: 'mono' },
    { key: 'longitude', label: 'field.longitude', display: 'mono' },
  ],
  telegram: [{ key: 'username', label: 'field.username' }],
  max: [{ key: 'username', label: 'field.usernameOrChannel' }],
  whatsapp: [
    { key: 'phone', label: 'field.phone', display: 'phone' },
    { key: 'message', label: 'field.message' },
  ],
  instagram: [{ key: 'username', label: 'field.username' }],
  tiktok: [{ key: 'username', label: 'field.username' }],
  linkedin: [{ key: 'username', label: 'field.profile' }],
  dzen: [{ key: 'username', label: 'field.channelName' }],
  boosty: [{ key: 'username', label: 'field.profile' }],
  vk: [{ key: 'url', label: 'field.profile', display: 'link' }],
  ok: [{ key: 'url', label: 'field.profileId', display: 'mono' }],
  vkvideo: [{ key: 'url', label: 'field.link', display: 'link' }],
  rutube: [{ key: 'url', label: 'field.link', display: 'link' }],
  youtube: [{ key: 'url', label: 'field.link', display: 'link' }],
  wifi: [
    { key: 'ssid', label: 'field.network' },
    { key: 'password', label: 'field.password', display: 'mono' },
    { key: 'encryption', label: 'field.encryption' },
  ],
  event: [
    { key: 'title', label: 'field.event' },
    { key: 'location', label: 'field.location' },
    { key: 'startDate', label: 'field.start' },
    { key: 'endDate', label: 'field.end' },
    { key: 'description', label: 'field.description' },
  ],
  bitcoin: [
    { key: 'address', label: 'field.address', display: 'mono' },
    { key: 'amount', label: 'field.amount' },
  ],
  ethereum: [
    { key: 'address', label: 'field.address', display: 'mono' },
    { key: 'amount', label: 'field.amount' },
  ],
  usdt: [
    { key: 'address', label: 'field.walletAddressTrc20', display: 'mono' },
    { key: 'amount', label: 'field.amount' },
  ],
  ton: [
    { key: 'address', label: 'field.address', display: 'mono' },
    { key: 'amount', label: 'field.amount' },
    { key: 'comment', label: 'field.comment' },
  ],
  solana: [
    { key: 'address', label: 'field.address', display: 'mono' },
    { key: 'amount', label: 'field.amount' },
  ],
  tron: [
    { key: 'address', label: 'field.address', display: 'mono' },
    { key: 'amount', label: 'field.amount' },
  ],
  litecoin: [
    { key: 'address', label: 'field.address', display: 'mono' },
    { key: 'amount', label: 'field.amount' },
  ],
  bnb: [
    { key: 'address', label: 'field.walletAddressBep20', display: 'mono' },
    { key: 'amount', label: 'field.amount' },
  ],
  cardano: [
    { key: 'address', label: 'field.address', display: 'mono' },
    { key: 'amount', label: 'field.amount' },
  ],
  xrp: [
    { key: 'address', label: 'field.address', display: 'mono' },
    { key: 'amount', label: 'field.amount' },
    { key: 'tag', label: 'field.destinationTag' },
  ],
  usdc: [
    { key: 'address', label: 'field.walletAddressErc20', display: 'mono' },
    { key: 'amount', label: 'field.amount' },
  ],
};

/**
 * Resolve content fields from payload data.
 * Returns only fields that have non-empty values.
 *
 * @param contentId - Numeric content id from payload (e.g. "1", "14")
 *   or component name (e.g. "url", "event"). Both are supported.
 * @param data - The content data object from payload.
 * @param contentListItems - Optional contentList for id→component resolution.
 */
export function resolveContentFields(
  contentId: string | undefined,
  data: Record<string, unknown> | undefined,
  contentListItems?: Array<{ id: string; component: string }>
): Array<{ label: string; value: string; display: ContentFieldDisplay }> {
  if (!contentId || !data) return [];

  // Try direct lookup by component name first
  let descriptors = contentFieldMap[contentId];

  // If not found, resolve numeric id → component via contentList
  if (!descriptors && contentListItems) {
    const item = contentListItems.find((c) => c.id === contentId);
    if (item) {
      descriptors = contentFieldMap[item.component];
    }
  }

  if (!descriptors) return [];

  return descriptors
    .map((d) => ({
      label: d.label,
      value: String(data[d.key] ?? ''),
      display: (d.display ?? 'text') as ContentFieldDisplay,
    }))
    .filter(
      (f) => f.value !== '' && f.value !== 'false' && f.value !== 'undefined'
    );
}
