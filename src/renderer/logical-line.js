// Joins the wrapped rows around a buffer row. cells[i] is the cell that holds text[i].
export function readLogicalLine(buffer, row) {
  let first = row;
  while (first > 0 && buffer.getLine(first)?.isWrapped) first -= 1;
  let text = '';
  const cells = [];
  for (let y = first; y === first || buffer.getLine(y)?.isWrapped; y += 1) {
    const line = buffer.getLine(y);
    if (!line) break;
    for (let x = 0; x < line.length; x += 1) {
      const cell = line.getCell(x);
      const width = cell.getWidth();
      if (width === 0) continue;
      const chars = cell.getChars() || ' ';
      text += chars;
      for (let i = 0; i < chars.length; i += 1) cells.push({ x, y, width });
    }
  }
  return { text, cells };
}
