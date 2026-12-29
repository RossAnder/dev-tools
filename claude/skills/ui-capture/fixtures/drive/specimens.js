// Answers the two example pairs of the specimen page by key, with a note on the first. Leaves one line
// per pair on how its specimens stand, and the page's answer line last.
(function () {
  var found = [];

  function press(key, target) {
    target.dispatchEvent(new KeyboardEvent('keydown', { key: key, bubbles: true, cancelable: true }));
  }

  function standing() {
    var frames = Array.prototype.slice.call(document.querySelectorAll('#sides iframe'));
    var boxes = frames.map(function (frame) { return frame.getBoundingClientRect(); });
    var whole = frames.every(function (frame) {
      var root = frame.contentDocument.documentElement;
      return root.querySelector('table') && root.scrollWidth <= root.clientWidth && root.scrollHeight <= root.clientHeight;
    });
    var alike = boxes.length === 2 && boxes[0].top === boxes[1].top &&
      boxes[0].width === boxes[1].width && boxes[0].height === boxes[1].height;
    return (whole ? 'whole' : 'cut') + (alike ? ', side by side at one size' : ', not alike');
  }

  // The frames of a pair load after it is shown.
  setTimeout(function () {
    var note = document.getElementById('note');
    found.push(standing());
    // A key pressed inside a specimen counts as well.
    press('2', document.querySelector('#sides iframe').contentDocument.body);
    note.value = 'the size does it,\tnot the colour';
    // A digit typed into the note is no answer.
    press('1', note);
    press('Enter', note);
    setTimeout(function () {
      found.push(standing());
      press('0', document.activeElement);
      document.getElementById('next').click();
      found.push(document.getElementById('line').textContent);
      document.documentElement.setAttribute('data-drive', found.join('\n'));
    }, 500);
  }, 500);
})();
