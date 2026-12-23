// Clicks the first picture twice and reads the text colour under both settings. Leaves one line per
// finding, each saying what was seen.
(function () {
  var large = document.getElementById('large');
  var shot = document.querySelector('.shot img');
  var found = [];
  var beside = shot.getBoundingClientRect().width;
  shot.click();
  var opened = large.querySelector('img');
  var width = opened ? opened.getBoundingClientRect().width : 0;
  found.push(large.open && width === shot.naturalWidth && width > beside ? 'full size' : 'click 1: ' + beside + ' to ' + width);
  (opened || shot).click();
  found.push(large.open ? 'still open' : 'closed');

  // The setting itself cannot be changed from a script, and the page follows color-scheme alone.
  function ink(scheme) {
    document.documentElement.style.colorScheme = scheme;
    return getComputedStyle(document.querySelector('.job')).color;
  }
  found.push(ink('light') !== ink('dark') ? 'two colours' : 'one colour');
  document.documentElement.style.colorScheme = '';
  found.push(getComputedStyle(document.documentElement).colorScheme);
  document.documentElement.setAttribute('data-drive', found.join('\n'));
})();
