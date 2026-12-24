const WIDTH = 64;
const inner = WIDTH - 4;
const between = (left, right) => `  ${left}${right.padStart(inner - left.length)}  `;
const rule = `  ${'─'.repeat(inner)}  `;
const next = [
  ['Slow Ferry', 'The Marram Band', '4:12'],
  ['Copper Kettle', 'Ada Finch', '2:58'],
  ['Night Bus to Orrin', 'Pale Harbour', '5:31'],
  ['Letters Home', 'June Tolliver', '3:07'],
];

const lines = [
  between('The Evening Show', '20:14'),
  rule,
  '',
  between('ON AIR', 'left'),
  between('▶ Lantern Street · Owen Vale', '1:46'),
  '',
  rule,
  between('NEXT', 'length'),
  ...next.map(([title, artist, length]) => between(`  ${title.padEnd(22)}${artist}`, length)),
  rule,
  between('PLAYED', ''),
  between(`  ${'Low Water'.padEnd(22)}Pale Harbour`, '3:49'),
  between(`  ${'First Frost'.padEnd(22)}Ada Finch`, '4:02'),
  '',
  between('space hold   n next   e edit the order', ''),
];
console.log(lines.map((line) => line.padEnd(WIDTH)).join('\n'));
