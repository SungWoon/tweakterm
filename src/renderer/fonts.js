const FALLBACKS = ['Cascadia Mono', 'Consolas', 'Malgun Gothic', 'monospace'];

export const FONT_CHOICES = [
  ['Monoplex KR', 'Monoplex KR (앱에 포함)'],
  ['D2Coding', 'D2Coding (앱에 포함)'],
  ['Cascadia Mono', 'Cascadia Mono'],
  ['Consolas', 'Consolas'],
];

export const familyList = (family) => [family, ...FALLBACKS.filter((name) => name !== family)].join(', ');

export const primaryFamily = (list) => list.split(',')[0].trim().replace(/^["']|["']$/g, '');

// xterm measures cells once, so bundled fonts have to be ready before it uses them.
export async function loadFonts(families) {
  try {
    await Promise.all(['', 'bold '].map((weight) => document.fonts.load(`${weight}16px ${families}`)));
  } catch (error) {
    console.warn(`could not load ${families}: ${error.message}`);
  }
}
