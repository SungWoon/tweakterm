const EMOJI = /(?![©®™])[\p{Extended_Pictographic}\p{Regional_Indicator}](?:[\uFE0E\uFE0F\u200D\u20E3]|\p{Emoji_Modifier}|\p{Extended_Pictographic}|[\u{E0020}-\u{E007F}])*|[0-9#*]\uFE0F\u20E3/gu;
// Quarter circles and braille dots that programs animate in front of the title.
const SPINNER = /^\s*[\u25D0-\u25D3\u2800-\u28FF]+(?=\s|$)/;

export const plainTitle = (title) => title.replace(SPINNER, '').replace(EMOJI, ' ').replace(/\s+/g, ' ').trim();
