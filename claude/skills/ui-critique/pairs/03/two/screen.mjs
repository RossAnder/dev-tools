const WIDTH = 78;
const inner = WIDTH - 2;
const hosts = [
  ['attic', '3 failed', '1 Nov 02:10', '212 GB', '11 of 14'],
  ['cellar', 'ok', '4 Nov 02:14', '1.4 TB', '14 of 14'],
  ['desk', 'ok', '4 Nov 02:31', '388 GB', '14 of 14'],
  ['garage', 'ok', '4 Nov 02:40', '96 GB', '13 of 14'],
  ['kitchen', 'ok', '4 Nov 02:42', '12 GB', '14 of 14'],
  ['laptop', 'ok', '4 Nov 03:05', '455 GB', '10 of 14'],
  ['mail', 'ok', '4 Nov 03:20', '61 GB', '14 of 14'],
  ['photos', 'ok', '4 Nov 03:22', '2.1 TB', '14 of 14'],
];

const row = ([name, status, copy, size, nights]) =>
  ` ${name.padEnd(14)}${status.padEnd(14)}${copy.padStart(14)}${size.padStart(13)}${nights.padStart(18)}`;
const boxed = (text) => `│${text.padEnd(inner)}│`;

const title = '─ Backups ';
const clock = ' Tue 4 Nov 07:12 ─';
const lines = [
  `┌${title}${'─'.repeat(inner - title.length - clock.length)}${clock}┐`,
  boxed(''),
  boxed(' Machines: 8     Copied last night: 7     Failed: 1     Total: 4.7 TB'),
  boxed(''),
  boxed(row(['Machine', 'Last night', 'Newest copy', 'Size', 'Nights copied'])),
  boxed(` ${'─'.repeat(inner - 2)} `),
  ...hosts.map((host) => boxed(row(host))),
  boxed(''),
  boxed(''),
  boxed(''),
  boxed(' enter open   r run again   q quit'),
  `└${'─'.repeat(inner)}┘`,
];
console.log(lines.join('\n'));
