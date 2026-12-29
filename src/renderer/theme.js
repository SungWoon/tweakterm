export function terminalOptions({ appearance, colors }) {
  const { fontFamily, fontSize, lineHeight, cursorStyle, cursorBlink, scrollback } = appearance;
  return {
    fontFamily,
    fontSize,
    lineHeight,
    cursorStyle,
    cursorBlink,
    scrollback,
    theme: { ...colors, background: `${colors.background}00` },
  };
}

const fileUrl = (path) => encodeURI(`file:///${path.replaceAll('\\', '/')}`).replace(/[#?]/g, encodeURIComponent);

export function applyPageTheme({ appearance, colors }) {
  const { style } = document.documentElement;
  style.setProperty('--bg', colors.background);
  style.setProperty('--fg', colors.foreground);
  style.setProperty('--padding', `${appearance.padding}px`);
  style.setProperty('--image', appearance.backgroundImage ? `url("${fileUrl(appearance.backgroundImage)}")` : 'none');
  style.setProperty('--image-opacity', appearance.backgroundImageOpacity);
}
