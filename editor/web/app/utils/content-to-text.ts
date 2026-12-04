import { contentList } from "../types/qr-editor";

/**
 * Convert a content component's structured data into the raw string that gets
 * encoded into the QR code (url, mailto:, WIFI:, BEGIN:VCARD, …).
 *
 * Pure and framework-agnostic so it can be reused by the live editor and any
 * other surface that needs to render QR content.
 */
export function formatContentText(
	component: string,
	data: Record<string, unknown>,
): string {
	switch (component) {
		case "url":
			return (data.url as string) || "";
		case "text":
			return (data.text as string) || "";
		case "mail": {
			const email = (data.email as string) || "";
			const subject = data.subject as string | undefined;
			const body = data.body as string | undefined;
			if (!email) return "";
			let mailto = `mailto:${email}`;
			const params: string[] = [];
			if (subject) params.push(`subject=${encodeURIComponent(subject)}`);
			if (body) params.push(`body=${encodeURIComponent(body)}`);
			if (params.length > 0) mailto += `?${params.join("&")}`;
			return mailto;
		}
		case "phone":
			return data.phone ? `tel:${data.phone}` : "";
		case "sms": {
			const phone = (data.phone as string) || "";
			const message = data.message as string | undefined;
			if (!phone) return "";
			return message
				? `sms:${phone}?body=${encodeURIComponent(message)}`
				: `sms:${phone}`;
		}
		case "vcard": {
			const firstName = data.firstName as string | undefined;
			const lastName = data.lastName as string | undefined;
			if (!firstName && !lastName) return "";
			let vcardText = "BEGIN:VCARD\nVERSION:3.0\n";
			if (firstName || lastName) {
				vcardText += `N:${lastName || ""};${firstName || ""};;;\n`;
				vcardText += `FN:${firstName || ""} ${lastName || ""}\n`;
			}
			if (data.organization) vcardText += `ORG:${data.organization}\n`;
			if (data.phone) vcardText += `TEL:${data.phone}\n`;
			if (data.email) vcardText += `EMAIL:${data.email}\n`;
			if (data.url) vcardText += `URL:${data.url}\n`;
			if (data.address) vcardText += `ADR:;;${data.address};;;;\n`;
			vcardText += "END:VCARD";
			return vcardText;
		}
		case "geolocation": {
			const lat = data.latitude as string | undefined;
			const lng = data.longitude as string | undefined;
			return lat && lng ? `geo:${lat},${lng}` : "";
		}
		case "telegram":
			return data.username ? `https://t.me/${data.username}` : "";
		case "whatsapp": {
			const phone = (data.phone as string) || "";
			const message = data.message as string | undefined;
			if (!phone) return "";
			const cleanPhone = phone.replace(/[^0-9]/g, "");
			return message
				? `https://wa.me/${cleanPhone}?text=${encodeURIComponent(message)}`
				: `https://wa.me/${cleanPhone}`;
		}
		case "instagram":
			return data.username ? `https://instagram.com/${data.username}` : "";
		case "tiktok":
			return data.username ? `https://tiktok.com/@${data.username}` : "";
		case "linkedin":
			return data.username ? `https://linkedin.com/in/${data.username}` : "";
		case "dzen":
			return data.username ? `https://dzen.ru/${data.username}` : "";
		case "boosty":
			return data.username ? `https://boosty.to/${data.username}` : "";
		case "vk":
			return data.url ? `https://vk.ru/${data.url}` : "";
		case "ok":
			return data.url ? `https://ok.ru/profile/${data.url}` : "";
		case "vkvideo":
			return (data.url as string) || "";
		case "rutube":
			return (data.url as string) || "";
		case "max":
			return data.username ? `https://max.ru/${data.username}` : "";
		case "wifi": {
			const ssid = (data.ssid as string) || "";
			const password = (data.password as string) || "";
			const encryption = (data.encryption as string) || "";
			const hidden = data.hidden as boolean | undefined;
			if (!ssid) return "";
			return `WIFI:T:${encryption};S:${ssid};P:${password};H:${hidden ? "true" : "false"};;`;
		}
		case "event": {
			const title = (data.title as string) || "";
			const location = data.location as string | undefined;
			const startDate = (data.startDate as string) || "";
			const endDate = (data.endDate as string) || "";
			const description = data.description as string | undefined;
			if (!title) return "";
			let vevent = "BEGIN:VEVENT\n";
			if (title) vevent += `SUMMARY:${title}\n`;
			if (location) vevent += `LOCATION:${location}\n`;
			if (startDate) vevent += `DTSTART:${startDate.replace(/[-:]/g, "")}\n`;
			if (endDate) vevent += `DTEND:${endDate.replace(/[-:]/g, "")}\n`;
			if (description) vevent += `DESCRIPTION:${description}\n`;
			vevent += "END:VEVENT";
			return vevent;
		}
		case "bitcoin": {
			const address = (data.address as string) || "";
			const amount = data.amount as string | undefined;
			if (!address) return "";
			return amount
				? `bitcoin:${address}?amount=${amount}`
				: `bitcoin:${address}`;
		}
		case "ethereum": {
			const address = (data.address as string) || "";
			const amount = data.amount as string | undefined;
			if (!address) return "";
			return amount
				? `ethereum:${address}?value=${amount}`
				: `ethereum:${address}`;
		}
		case "usdt": {
			const address = (data.address as string) || "";
			const amount = data.amount as string | undefined;
			if (!address) return "";
			return amount ? `tron:${address}?amount=${amount}` : `tron:${address}`;
		}
		case "ton": {
			const address = (data.address as string) || "";
			const amount = data.amount as string | undefined;
			const comment = data.comment as string | undefined;
			if (!address) return "";
			const params: string[] = [];
			if (amount) params.push(`amount=${amount}`);
			if (comment) params.push(`text=${encodeURIComponent(comment)}`);
			return params.length > 0
				? `ton://transfer/${address}?${params.join("&")}`
				: `ton://transfer/${address}`;
		}
		case "solana": {
			const address = (data.address as string) || "";
			const amount = data.amount as string | undefined;
			if (!address) return "";
			return amount
				? `solana:${address}?amount=${amount}`
				: `solana:${address}`;
		}
		case "tron": {
			const address = (data.address as string) || "";
			const amount = data.amount as string | undefined;
			if (!address) return "";
			return amount ? `tron:${address}?amount=${amount}` : `tron:${address}`;
		}
		case "litecoin": {
			const address = (data.address as string) || "";
			const amount = data.amount as string | undefined;
			if (!address) return "";
			return amount
				? `litecoin:${address}?amount=${amount}`
				: `litecoin:${address}`;
		}
		case "bnb": {
			const address = (data.address as string) || "";
			const amount = data.amount as string | undefined;
			if (!address) return "";
			return amount ? `bnb:${address}?amount=${amount}` : `bnb:${address}`;
		}
		case "cardano": {
			const address = (data.address as string) || "";
			const amount = data.amount as string | undefined;
			if (!address) return "";
			return amount
				? `web+cardano:${address}?amount=${amount}`
				: `web+cardano:${address}`;
		}
		case "xrp": {
			const address = (data.address as string) || "";
			const amount = data.amount as string | undefined;
			const tag = data.tag as string | undefined;
			if (!address) return "";
			const params: string[] = [];
			if (amount) params.push(`amount=${amount}`);
			if (tag) params.push(`dt=${tag}`);
			return params.length > 0
				? `xrpl:${address}?${params.join("&")}`
				: `xrpl:${address}`;
		}
		case "usdc": {
			const address = (data.address as string) || "";
			const amount = data.amount as string | undefined;
			if (!address) return "";
			return amount
				? `ethereum:${address}?value=${amount}`
				: `ethereum:${address}`;
		}
		default:
			return "";
	}
}

/**
 * Resolve the encoded text for a content selection: looks up the component by
 * `contentId` in `contentList` and formats the data. Returns an empty string
 * when the id or data is missing.
 */
export function contentToText(
	contentId: string | null | undefined,
	data: Record<string, unknown> | null | undefined,
): string {
	if (!contentId || !data) return "";
	const item = contentList.find((c) => c.id === contentId);
	if (!item) return "";
	return formatContentText(item.component, data);
}
