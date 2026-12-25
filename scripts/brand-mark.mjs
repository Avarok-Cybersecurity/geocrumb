// Generates assets/mark.svg and assets/mark-ondark.svg: a square split into four cells, one of
// them split again, and one cell of that split again and marked: the recursive subdivision a
// geohash describes, ending at one small cell. Colours from assets/palette.json.
// Usage: node scripts/brand-mark.mjs
import { readFileSync, writeFileSync } from 'node:fs';

export function loadPalette() {
  return JSON.parse(readFileSync(new URL('../assets/palette.json', import.meta.url), 'utf8'));
}

const GAP = 3;

// Splits the square [x, y, size] into four cells; returns them in reading order.
function quarters([x, y, size]) {
  const h = (size - GAP) / 2;
  return [
    [x, y, h],
    [x + h + GAP, y, h],
    [x, y + h + GAP, h],
    [x + h + GAP, y + h + GAP, h],
  ];
}

// Each level keeps three cells and descends into the top-right one; the last cell is the crumb.
function cells(depth) {
  const out = [];
  let square = [2, 2, 60];
  for (let level = 0; level < depth; level += 1) {
    const [tl, tr, bl, br] = quarters(square);
    out.push(tl, bl, br);
    square = tr;
  }
  return { kept: out, crumb: square };
}

export function markBody(colours) {
  const { kept, crumb } = cells(3);
  const rect = ([x, y, s], fill, opacity) =>
    `<rect x="${x.toFixed(2)}" y="${y.toFixed(2)}" width="${s.toFixed(2)}" height="${s.toFixed(2)}" rx="1.5" fill="${fill}"${opacity ? ` fill-opacity="${opacity}"` : ''}/>`;
  return [
    ...kept.map((c, i) => rect(c, colours.a, i < 3 ? '0.55' : undefined)),
    rect(crumb, colours.b),
  ].join('\n  ');
}

function markSvg(name, colours) {
  return `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 64 64" width="64" height="64" role="img" aria-label="${name}">
  <title>${name}</title>
  ${markBody(colours)}
</svg>
`;
}

if (import.meta.url === `file://${process.argv[1]}`) {
  const p = loadPalette();
  writeFileSync(new URL('../assets/mark.svg', import.meta.url), markSvg(p.name, p.mark.light));
  writeFileSync(new URL('../assets/mark-ondark.svg', import.meta.url), markSvg(p.name, p.mark.dark));
  console.log('wrote assets/mark.svg and assets/mark-ondark.svg');
}
