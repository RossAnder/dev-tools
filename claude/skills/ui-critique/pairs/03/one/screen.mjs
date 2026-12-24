const WIDTH = 78;
const hosts = [
  ['attic', '■■■■■■■■■■■···', '1 Nov 02:10', '212 GB', 'no copy for 3 nights'],
  ['cellar', '■■■■■■■■■■■■■■', '4 Nov 02:14', '1.4 TB', ''],
  ['desk', '■■■■■■■■■■■■■■', '4 Nov 02:31', '388 GB', ''],
  ['garage', '■■■■■·■■■■■■■■', '4 Nov 02:40', '96 GB', ''],
  ['kitchen', '■■■■■■■■■■■■■■', '4 Nov 02:42', '12 GB', ''],
  ['laptop', '■■··■■■■■··■■■', '4 Nov 03:05', '455 GB', ''],
  ['mail', '■■■■■■■■■■■■■■', '4 Nov 03:20', '61 GB', ''],
  ['photos', '■■■■■■■■■■■■■■', '4 Nov 03:22', '2.1 TB', ''],
];

const row = ([name, nights, copy, size, note]) =>
  `  ${name.padEnd(10)}${nights.padEnd(17)}${copy.padStart(12)}${size.padStart(9)}   ${note}`;

const [attic, ...rest] = hosts;
const lines = [
  '',
  `  attic needs you.${'Tuesday 4 November, 07:12'.padStart(WIDTH - 20)}`,
  '  The other seven were copied last night.',
  '',
  `${' '.repeat(12)}${'last 14 nights'.padEnd(17)}${'newest copy'.padStart(12)}${'size'.padStart(9)}`,
  '',
  row(attic),
  '',
  ...rest.map(row),
  '',
  '  ■ copied   · no copy',
  '',
  '  enter open   r run again   q quit',
];
console.log(lines.map((line) => line.padEnd(WIDTH)).join('\n'));
