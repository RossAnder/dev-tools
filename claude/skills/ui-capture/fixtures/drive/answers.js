// Answers every pair of the critic's answer page by key. Leaves one line per pair, with its job, what it
// shows and the two files it loads, any fault it saw, and the page's answer line last.
(function () {
  // Pressed in turn, one entry per pair.
  var KEYS = [['ArrowLeft'], ['ArrowRight', '1'], ['0'], ['ArrowLeft', '3', '4'], ['ArrowRight', '2', '2'], ['ArrowLeft', 'ArrowRight']];
  var found = [];
  var seen = 0;

  function byId(id) { return document.getElementById(id); }

  function press(key, target) {
    target.dispatchEvent(new KeyboardEvent('keydown', { key: key, bubbles: true, cancelable: true }));
  }

  // Everything the page says about a pair, but for the brief's own words and the count.
  function said(job, shows) {
    var words = [byId('asking').innerText.replace(byId('place').innerText, '').replace(job, '').replace(shows, ''), document.title];
    document.querySelectorAll('#asking [alt], #asking [title], #asking [aria-label], #asking [placeholder]').forEach(function (element) {
      ['alt', 'title', 'aria-label', 'placeholder'].forEach(function (name) { words.push(element.getAttribute(name) || ''); });
    });
    return words.join('\n');
  }

  function look() {
    var job = /^The job: (.*)\. Which does it better\?$/.exec(byId('question').textContent)[1];
    var shows = /^Both show (.*)\.$/.exec(byId('shown').textContent)[1];
    var screens = Array.prototype.slice.call(document.querySelectorAll('#sides img, #sides iframe'));
    var boxes = screens.map(function (screen) { return screen.getBoundingClientRect(); });
    var sources = screens.map(function (screen) { return screen.getAttribute('src'); });
    var label = /\b(one|two|pairs?|breaks?|\d\d)\b|\w-\d|\.(png|txt)/i.exec(said(job, shows));
    found.push([job, shows].concat(sources).join(' | '));
    if (label) found.push('a label shows: ' + label[0]);
    if (Number(sources[0].split('/')[0]) === seen + 1) found.push('its place is its number');
    if (document.querySelector('#asking [aria-pressed="true"]')) found.push('it is answered before a key is pressed');
    if (screens.some(function (screen) { return screen.tagName === 'IMG' && !screen.naturalWidth; })) found.push('a picture did not load');
    // A scaled frame is measured with a rounding error.
    var alike = boxes.length === 2 && ['top', 'width', 'height'].every(function (key) {
      return Math.abs(boxes[0][key] - boxes[1][key]) < 0.1;
    });
    if (!alike || boxes[0].width < 500) found.push('the two are not alike and large');
  }

  function finish() {
    if (byId('missing').textContent) found.push(byId('missing').textContent);
    found.push(byId('line').textContent);
    document.documentElement.setAttribute('data-drive', found.join('\n'));
  }

  function step() {
    if (byId('asking').hidden) return finish();
    // The pictures of a pair load after it is shown.
    if (!Array.prototype.every.call(document.querySelectorAll('#sides img'), function (img) { return img.complete; })) {
      setTimeout(step, 20);
      return;
    }
    look();
    KEYS[seen % KEYS.length].forEach(function (key) { press(key, document.body); });
    if (seen === 0) {
      byId('note').value = 'the map,\tnot the list';
      // A digit typed into the note is no answer.
      press('1', byId('note'));
      press('Enter', byId('note'));
    } else {
      byId('next').click();
    }
    seen += 1;
    setTimeout(step, 0);
  }

  step();
})();
