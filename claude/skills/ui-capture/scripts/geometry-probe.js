// Browser-side layout check for the ui-capture contract. Load it into the page under capture
// (a script tag, Playwright's addScriptTag, or render.sh's injection), wait for fonts and two
// animation frames, then call uiCaptureGeometry(): it returns the state's geometry.json array,
// [{kind, locator, detail}] with kind overflow, clipping, overlap or offscreen, empty when clean.
// uiCaptureReport({must_fit, theme}) returns what else was measured, the state's capture.json object
// without its errors, which only the capture command can collect.
// Both read layout only and never change the page. An element carrying data-capture-overlay, and
// everything in it, is a deliberate overlay and is left out of overlap and covered.
(function (global) {
  'use strict';

  // Raise it with every change to what is reported, so that a stale copy in a project shows.
  var PROBE_VERSION = 'web-3';

/*
<!-- SHARED-BLOCK:ui-geometry-rules START -->
*/
// The measuring rules that hold on every stack, the same line for line in geometry-probe.js and
// geometry-walker.js, since a project copies only the one for its stack.

// Rounding, and glyphs that overhang their line, stay under this many pixels.
var TOLERANCE = 1;
var OVERLAP_MIN = 2;
// A block this far off its peers or further is an indent, and one nearer than the least is not seen.
var MISALIGNED_MIN = 2;
var INDENT_MIN = 16;
var PEERS_MIN = 3;
var NUMBER = /^[(+\-\u2212\u2013]?\s*[$\u20ac\u00a3\u00a5]?\s*[+\-\u2212]?\d[\d.,\s'\u2019]*[)%]?(\s?[a-z\u00b5$\u20ac\u00a3\u00a5]{1,3})?$/i;
var SIDES = ['left', 'right', 'top', 'bottom'];
var OPPOSITE = { left: 'right', right: 'left', top: 'bottom', bottom: 'top' };

function round(n) {
    return Math.round(n);
}

function box(left, top, right, bottom) {
    return { left: left, top: top, right: right, bottom: bottom, width: right - left, height: bottom - top };
}

function sizeText(r) {
    return round(r.width) + 'x' + round(r.height);
}

function rectText(r) {
    return '[' + round(r.left) + ',' + round(r.top) + ' ' + sizeText(r) + ']';
}

// The part of r inside clip, or null when nothing of it is there. A clip of null cuts nothing.
function clipTo(r, clip) {
    if (!r || !clip) return r;
    var cut = box(Math.max(r.left, clip.left), Math.max(r.top, clip.top),
                  Math.min(r.right, clip.right), Math.min(r.bottom, clip.bottom));
    return cut.width > 0 && cut.height > 0 ? cut : null;
}

function crossing(a, b) {
    var hit = clipTo(a, b);
    return hit && hit.width > OVERLAP_MIN && hit.height > OVERLAP_MIN ? hit : null;
}

function isInside(inner, outer) {
    return inner.left >= outer.left - TOLERANCE && inner.right <= outer.right + TOLERANCE &&
        inner.top >= outer.top - TOLERANCE && inner.bottom <= outer.bottom + TOLERANCE;
}

function isLargeEnough(rect) {
    return !!rect && rect.width > TOLERANCE && rect.height > TOLERANCE;
}

function pastLine(side, at, line) {
    return side === 'left' || side === 'top' ? line - at : at - line;
}

function clipSides(rect) {
    var sides = {};
    SIDES.forEach(function (side) { sides[side] = { kind: 'clip', line: rect[side] }; });
    return sides;
}

// Keeps fault in worst, which holds one fault of each kind, when it is further past than the one there.
function keepWorst(worst, fault) {
    if (fault && !(worst[fault.kind] && worst[fault.kind].past >= fault.past)) worst[fault.kind] = fault;
}

// place names the box whose edge is passed, or the window for a fault of kind offscreen.
function faultText(type, rect, fault, place) {
    var what = (type === 'text' ? 'text ' : 'box ') + rectText(rect);
    var past = Math.max(1, round(fault.past)) + 'px ';
    if (fault.kind === 'overflow') return what + ' spills ' + past + 'past the ' + fault.side + ' edge of ' + place;
    if (fault.kind === 'clipping') return what + ' is cut ' + past + 'at the ' + fault.side + ' edge of ' + place;
    return what + ' is ' + past + 'outside ' + place + ' on the ' + fault.side;
}

function crossText(a, b, hit) {
    return rectText(a) + ' crosses ' + rectText(b) + ' by ' + sizeText(hit);
}

function andMore(count) {
    return count > 1 ? ', and ' + (count - 1) + ' more' : '';
}

// The boxes that stand alone on their height, top to bottom, so that each is above the next.
function stacked(boxes) {
    var sorted = boxes.slice().sort(function (a, b) { return a.rect.top - b.rect.top; });
    var floor = -Infinity;
    return sorted.filter(function (one, i) {
        var clear = one.rect.top >= floor - TOLERANCE &&
            (i + 1 === sorted.length || sorted[i + 1].rect.top >= one.rect.bottom - TOLERANCE);
        floor = Math.max(floor, one.rect.bottom);
        return clear;
    });
}

// The boxes sharing the commonest coordinate on one side.
function sharing(boxes, side) {
    var best = [];
    boxes.forEach(function (one) {
        var same = boxes.filter(function (other) { return Math.abs(other.rect[side] - one.rect[side]) <= TOLERANCE; });
        if (same.length > best.length) best = same;
    });
    return best;
}

// The one block whose left edge is a little off the edge its peers share, as {one, detail}, or null.
function strayBlock(blocks) {
    var stack = stacked(blocks);
    var peers = sharing(stack, 'left');
    if (peers.length < PEERS_MIN || peers.length * 2 < stack.length) return null;
    var edge = peers[0].rect.left;
    // Two blocks off together are a second level, not a slip.
    var strays = stack.filter(function (one) {
        var off = Math.abs(one.rect.left - edge);
        return peers.indexOf(one) < 0 && off >= MISALIGNED_MIN && off < INDENT_MIN;
    });
    if (strays.length !== 1) return null;
    return {
        one: strays[0],
        detail: 'left edge ' + round(Math.abs(strays[0].rect.left - edge)) + ' px off its ' + peers.length + ' peers'
    };
}

// Whether a block with this much room before and after it is centred, where its left edge says nothing.
function isCentred(before, after) {
    return before > TOLERANCE && Math.abs(before - after) <= TOLERANCE;
}

// The one number of a column that ends off the edge all the others end on, as {one, detail}, or null.
// Numbers that line up on the left or the middle instead have no stray.
function strayNumber(column) {
    if (column.length <= PEERS_MIN || stacked(column).length !== column.length) return null;
    var peers = sharing(column, 'right');
    if (peers.length !== column.length - 1) return null;
    var stray = column.filter(function (one) { return peers.indexOf(one) < 0; })[0];
    var off = stray.rect.right - peers[0].rect.right;
    if (Math.abs(off) < MISALIGNED_MIN) return null;
    function middle(one) { return (one.rect.left + one.rect.right) / 2; }
    var alongLeft = peers.every(function (one) { return Math.abs(one.rect.left - stray.rect.left) <= TOLERANCE; });
    var alongMiddle = peers.every(function (one) { return Math.abs(middle(one) - middle(stray)) <= TOLERANCE; });
    if (alongLeft || alongMiddle) return null;
    return {
        one: stray,
        detail: 'number ends ' + round(Math.abs(off)) + ' px ' + (off < 0 ? 'left' : 'right') +
            ' of the edge its ' + peers.length + ' peers share'
    };
}

// A state's capture.json object without its errors. A list with nothing in it is left out.
function reportFrom(size, content, lists, version, options) {
    var report = { size: size, content: content };
    if (options && options.must_fit !== undefined) report.must_fit = !!options.must_fit;
    if (options && options.theme) report.theme = options.theme;
    Object.keys(lists).forEach(function (key) {
        if (lists[key].length) report[key] = lists[key];
    });
    report.probe = version;
    return report;
}
/*
<!-- SHARED-BLOCK:ui-geometry-rules END -->
*/

  var SKIP_TAGS = {
    HEAD: 1, SCRIPT: 1, STYLE: 1, LINK: 1, META: 1, TITLE: 1, NOSCRIPT: 1, TEMPLATE: 1, BR: 1, WBR: 1
  };
  var REPLACED_TAGS = {
    IMG: 1, SVG: 1, VIDEO: 1, CANVAS: 1, IFRAME: 1, INPUT: 1, SELECT: 1, TEXTAREA: 1, OBJECT: 1, EMBED: 1
  };
  // Parts of an svg that draw nothing where they stand, plus text on a curve and embedded HTML,
  // whose boxes say nothing exact about where the glyphs are.
  var SVG_SKIP_TAGS = {
    DEFS: 1, SYMBOL: 1, CLIPPATH: 1, MASK: 1, PATTERN: 1, MARKER: 1, DESC: 1, METADATA: 1,
    TEXTPATH: 1, FOREIGNOBJECT: 1
  };

  // An element of an inline svg keeps the case it was written in; an HTML one reads upper case.
  function tagOf(el) {
    return el.tagName.toUpperCase();
  }

  function cssEscape(s) {
    return global.CSS && global.CSS.escape ? global.CSS.escape(s) : String(s).replace(/[^\w-]/g, '\\$&');
  }

  function matchesOne(doc, selector) {
    try {
      return doc.querySelectorAll(selector).length === 1;
    } catch (e) {
      return false;
    }
  }

  function isUniqueId(el) {
    return !!el.id && matchesOne(el.ownerDocument, '#' + cssEscape(el.id));
  }

  function segment(el) {
    var s = el.tagName.toLowerCase();
    var cls = typeof el.className === 'string' ? el.className.trim().split(/\s+/).filter(Boolean) : [];
    for (var i = 0; i < cls.length && i < 2; i++) s += '.' + cssEscape(cls[i]);
    var parent = el.parentElement;
    if (parent) {
      var index = Array.prototype.indexOf.call(parent.children, el) + 1;
      if (parent.children.length > 1) s += ':nth-child(' + index + ')';
    }
    return s;
  }

  // A CSS selector for el: its id when unique, else the path to it from the nearest ancestor with a
  // unique id, or from the body. A path of five segments or more is cut where it matches el alone.
  function locator(el) {
    if (el === el.ownerDocument.documentElement) return 'html';
    if (el === el.ownerDocument.body) return 'body';
    if (isUniqueId(el)) return '#' + cssEscape(el.id);
    var parts = [];
    var node = el;
    while (node && node.nodeType === 1 && (parts.length < 5 || !matchesOne(el.ownerDocument, parts.join(' > ')))) {
      if (node === node.ownerDocument.body) {
        parts.unshift('body');
        break;
      }
      if (node !== el && isUniqueId(node)) {
        parts.unshift('#' + cssEscape(node.id));
        return parts.join(' > ');
      }
      parts.unshift(segment(node));
      node = node.parentElement;
    }
    return parts.join(' > ');
  }

  function rendered(el, style) {
    if (SKIP_TAGS[tagOf(el)]) return false;
    if (style.display === 'none') return false;
    if (parseFloat(style.opacity) === 0) return false;
    // The content of a closed details keeps its layout boxes though nothing of it is drawn.
    if (el.checkVisibility && !el.checkVisibility()) return false;
    return el.getClientRects().length > 0;
  }

  // Screen-reader-only and similar boxes, which draw neither themselves nor their text. A box squeezed
  // to nothing is not one while its overflow shows, since its words are still drawn past its edge.
  function visuallyHidden(rect, style) {
    if (/rect\(\s*0|rect\(([^,\s]+)(,?\s\1){3}\)/.test(style.clip)) return true;
    var narrow = rect.width <= TOLERANCE;
    var flat = rect.height <= TOLERANCE;
    if ((narrow && clipsOrScrolls(style.overflowX)) || (flat && clipsOrScrolls(style.overflowY))) return true;
    // On a box of no size these shapes leave nothing; one with a negative inset can reach past the box.
    return (narrow || flat) && /^(inset\([^-]*\)|circle\(0(px|%)?\b.*\)|polygon\([0px%, ]+\))$/.test(style.clipPath);
  }

  function clipsOrScrolls(value) {
    return value !== 'visible';
  }

  function scrolls(value) {
    return value === 'auto' || value === 'scroll' || value === 'overlay';
  }

  // How many pixels of the window one layout pixel of el takes on each axis, which a transform or a
  // zoom on it or around it changes. Client sizes and computed lengths are in layout pixels.
  function scaleOf(el, rect) {
    return {
      x: el.offsetWidth ? rect.width / el.offsetWidth : 1,
      y: el.offsetHeight ? rect.height / el.offsetHeight : 1
    };
  }

  // The visible box el gives its content: its padding box on each axis it clips or scrolls, cut
  // to the clip it sits in itself.
  function clipFor(el, rect, style, outer) {
    var left = -Infinity;
    var right = Infinity;
    var top = -Infinity;
    var bottom = Infinity;
    var scale = scaleOf(el, rect);
    if (clipsOrScrolls(style.overflowX)) {
      left = rect.left + el.clientLeft * scale.x;
      right = left + el.clientWidth * scale.x;
    }
    if (clipsOrScrolls(style.overflowY)) {
      top = rect.top + el.clientTop * scale.y;
      bottom = top + el.clientHeight * scale.y;
    }
    var own = box(left, top, right, bottom);
    if (!outer) return own;
    return clipTo(own, outer) || box(0, 0, 0, 0);
  }

  // The line boxes of el's own text, from its direct text nodes, which can reach past el's box.
  function ownTextRects(el, doc) {
    var rects = [];
    for (var n = el.firstChild; n; n = n.nextSibling) {
      if (n.nodeType !== 3 || !/\S/.test(n.nodeValue)) continue;
      var range = doc.createRange();
      range.selectNodeContents(n);
      var list = range.getClientRects();
      for (var i = 0; i < list.length; i++) {
        if (list[i].width > 0 && list[i].height > 0) rects.push(list[i]);
      }
    }
    return rects;
  }

  // An element holding nothing but its own background: a swatch, a bar, a dot.
  function isPaintedBox(el, style) {
    if (el.firstElementChild || /\S/.test(el.textContent)) return false;
    return hasGround(style);
  }

  // The matrix turning what stands in a box of this style, given the one around it. Null turns nothing.
  function turnOf(style, outer, win) {
    var own = /^-?[\d.e-]+deg$/.test(style.rotate) ? 'rotate(' + style.rotate + ')' : '';
    if (style.transform && style.transform !== 'none') own += ' ' + style.transform;
    if (!own) return outer;
    var turn = new win.DOMMatrixReadOnly(own);
    return outer ? outer.multiply(turn) : turn;
  }

  function isLevel(turn) {
    return Math.abs(turn.b) < 0.01 && Math.abs(turn.c) < 0.01;
  }

  // A slanted label's box is mostly empty corners, so two such boxes can cross while the glyphs do not.
  function isSlanted(turn) {
    if (!turn) return false;
    var quarterTurn = Math.abs(turn.a) < 0.01 && Math.abs(turn.d) < 0.01;
    return !isLevel(turn) && !quarterTurn;
  }

  // Adds the text el draws inside an inline svg to items, as boxes of its outermost <text>.
  // Returns false when nothing below el is drawn.
  function collectSvgText(el, mine, win, items, check) {
    var style = win.getComputedStyle(el);
    var tag = tagOf(el);
    if (SVG_SKIP_TAGS[tag] || SKIP_TAGS[tag] || style.display === 'none' || parseFloat(style.opacity) === 0) return false;
    if (!mine.svgText && tag === 'TEXT') {
      mine.turn = el.getScreenCTM && el.getScreenCTM();
      if (isSlanted(mine.turn)) return false;
      mine.svgText = el;
    }
    if (!mine.svgText || style.visibility !== 'visible') return true;
    var boxes = ownTextRects(el, el.ownerDocument);
    check({
      el: mine.svgText, source: el, type: 'text', rects: boxes, sides: SIDES, style: style, margins: null,
      clip: mine.clip, bounds: mine.bounds, block: null, layer: mine.layer, pinned: mine.pinned, turn: mine.turn
    });
    if (mine.marked) return true;
    for (var i = 0; i < boxes.length; i++) {
      var seen = clipTo(boxes[i], mine.clip);
      if (seen) {
        items.push({
          el: mine.svgText, source: el, rect: seen, full: boxes[i], clip: mine.clip, style: style,
          layer: mine.layer, svg: mine.svg, type: 'text', pinned: mine.pinned, turn: mine.turn
        });
      }
    }
    return true;
  }

  // One walk over the page: the bounds faults found on the way, the visible content boxes (items),
  // the coloured boxes that hold something (grounds), the blocks an ellipsis shortened, the
  // scrollers, and the elements that are drawn.
  function measure(root) {
    var doc = (root && root.ownerDocument) || global.document;
    var win = doc.defaultView || global;
    var scope = root || doc.body || doc.documentElement;
    var out = [];
    var viewW = doc.documentElement.clientWidth || win.innerWidth;
    var viewH = doc.documentElement.clientHeight || win.innerHeight;
    // stuck: the page does not scroll to what is below the window. below: how far content that no
    // scrolling reaches goes past the window's bottom.
    var view = { width: viewW, height: viewH, scrollY: win.scrollY || 0, stuck: false, below: 0 };
    var checks = [];
    function check(item) {
      if (item.rects.length) checks.push(item);
    }

    var docWidth = doc.documentElement.scrollWidth;
    if (docWidth > viewW + TOLERANCE) {
      out.push({
        kind: 'overflow',
        locator: 'html',
        detail: 'document scrollWidth ' + docWidth + ' > viewport width ' + viewW
      });
    }

    // Per element: the visible box its clipping or scrolling ancestors leave it (null when none
    // clips it), the same for an absolute or fixed child, whose containing block can sit above
    // those ancestors, the bounds its content is measured against, innermost first, with the same two
    // variants, the block whose lines it sits in, the colour behind it, the nearest out-of-flow or
    // sticky ancestor (its layer), whether it is marked as a deliberate overlay, the inline svg
    // and the <text> it sits in, the fixed ancestor that keeps it still while the page scrolls
    // (pinned), the same for a fixed child, and the matrix that turns it.
    var info = new Map();
    var items = [];
    var grounds = [];
    var shortened = new Set();
    var scrollers = [];
    var drawn = [];
    var rootStyle = win.getComputedStyle(doc.documentElement);
    // The body's overflow is the window's own while the root sets none.
    var bodyScrollsWindow = rootStyle.overflowX === 'visible' && rootStyle.overflowY === 'visible';
    var windowStyle = bodyScrollsWindow && doc.body ? win.getComputedStyle(doc.body) : rootStyle;
    var isPageBehind = false;
    var clippingBody = null;
    var walker = doc.createTreeWalker(scope, 1);
    var el = scope;
    while (el) {
      var parentInfo = info.get(el.parentElement) ||
        {
          clip: null, absClip: null, fixedClip: null, bounds: null, absBounds: null, fixedBounds: null,
          block: null, ground: 'rgb(255, 255, 255)', layer: null, skip: false,
          marked: !!(scope.parentElement && scope.parentElement.closest('[data-capture-overlay]')),
          svg: null, svgText: null, pinned: null, fixedPinned: null, holdsFixed: false, turn: null
        };
      var mine = {
        clip: parentInfo.clip,
        absClip: parentInfo.absClip,
        fixedClip: parentInfo.fixedClip,
        bounds: parentInfo.bounds,
        absBounds: parentInfo.absBounds,
        fixedBounds: parentInfo.fixedBounds,
        block: parentInfo.block,
        ground: parentInfo.ground,
        layer: parentInfo.layer,
        skip: parentInfo.skip,
        marked: parentInfo.marked || el.hasAttribute('data-capture-overlay'),
        svg: parentInfo.svg,
        svgText: parentInfo.svgText,
        pinned: parentInfo.pinned,
        fixedPinned: parentInfo.fixedPinned,
        holdsFixed: parentInfo.holdsFixed,
        turn: parentInfo.turn
      };
      info.set(el, mine);
      if (mine.skip) {
        el = walker.nextNode();
        continue;
      }
      if (mine.svg) {
        mine.skip = !collectSvgText(el, mine, win, items, check);
        el = walker.nextNode();
        continue;
      }
      var style = win.getComputedStyle(el);
      if (style.display === 'contents') {
        el = walker.nextNode();
        continue;
      }
      if (style.position === 'absolute') {
        mine.clip = parentInfo.absClip;
        mine.bounds = { lift: 'placed', prev: parentInfo.absBounds };
      } else if (style.position === 'fixed') {
        mine.clip = parentInfo.fixedClip;
        mine.bounds = { lift: 'free', prev: parentInfo.fixedBounds };
        mine.pinned = mine.holdsFixed && !isTopLayer(el) ? mine.fixedPinned : el;
      } else if (tagOf(el) === 'LEGEND') {
        // A legend stands on its fieldset's border by design.
        mine.bounds = { lift: 'free', prev: parentInfo.bounds };
      }
      if (!rendered(el, style)) {
        mine.skip = true;
        el = walker.nextNode();
        continue;
      }
      var rect = el.getBoundingClientRect();
      // visibility is inherited and overridable, so a hidden box is not measured but its descendants are.
      var hidden = style.visibility !== 'visible' || visuallyHidden(rect, style);
      // A box of no size shows nothing of itself, though its text may still be drawn.
      var showsBox = !hidden && isLargeEnough(rect);
      var isRoot = el === doc.documentElement || el === doc.body;
      var outOfFlow = style.position === 'absolute' || style.position === 'fixed';
      if (style.position === 'absolute' && showsBox && hasGround(style)) mine.bounds.ground = rect;

      var outerClip = mine.clip;
      var outerBounds = mine.bounds;
      // The overflow that applies to the window clips nothing the offscreen check skips.
      var ownsWindow = el === doc.documentElement || (el === doc.body && bodyScrollsWindow);
      // Neither overflow nor a transform applies to a non-replaced inline box.
      var replaced = REPLACED_TAGS[tagOf(el)];
      var isBox = style.display !== 'inline' || replaced;
      if (isBox) mine.turn = turnOf(style, parentInfo.turn, win);
      var clips = !ownsWindow && isBox &&
        (clipsOrScrolls(style.overflowX) || clipsOrScrolls(style.overflowY));
      if (clips) mine.clip = clipFor(el, rect, style, outerClip);
      if (clips && el === doc.body) clippingBody = el;
      // The root's ground fills the window, so it has no edge to pass.
      var edges = isRoot || !showsBox ? null : visibleEdges(el, rect, style, parentInfo.ground);
      if (!ownsWindow && !replaced) mine.bounds = boundsFor(el, rect, style, clips, edges, outerBounds);
      if (style.backgroundImage !== 'none') mine.ground = null;
      else if (!isClear(style.backgroundColor)) mine.ground = style.backgroundColor;
      // An inline box is shortened with the line it sits in.
      if (!/^inline/.test(style.display)) mine.block = el;

      // A sticky bar slides over the rows it heads, as an absolute or fixed box does.
      if (outOfFlow || style.position === 'sticky') mine.layer = el;

      var type = replaced ? 'replaced' : isPaintedBox(el, style) ? 'paint' : 'text';
      if (showsBox) {
        drawn.push({ el: el, rect: rect, style: style });
        isPageBehind = isPageBehind || holdsPageBehind(el, rect, style, mine.pinned === el, view);
        if (!replaced && clips && (scrolls(style.overflowX) || scrolls(style.overflowY))) scrollers.push(el);
        if (!mine.marked && !isRoot && type === 'text' && hasGround(style)) {
          // The box around a wrapped inline element takes in words before and after it on its lines.
          var painted = isBox ? [rect] : el.getClientRects();
          for (var p = 0; p < painted.length; p++) {
            var ground = clipTo(painted[p], outerClip);
            if (ground) grounds.push({ el: el, rect: ground, layer: mine.layer, type: 'ground', pinned: mine.pinned });
          }
        }
      }
      if (showsBox || (!hidden && type === 'text')) {
        var boxes = type === 'text' ? ownTextRects(el, doc) : [rect];
        // A box's own text scrolls inside it; the box itself is cut only by its ancestors.
        var boxClip = type === 'text' ? mine.clip : outerClip;
        if (type === 'text') {
          check({
            el: el, source: el, type: type, rects: boxes, sides: SIDES, style: style, margins: null,
            clip: mine.clip, bounds: mine.bounds, block: mine.block || el, layer: mine.layer,
            pinned: mine.pinned, turn: mine.turn
          });
          noteShortened(boxes, mine.bounds, mine.block || el, win, shortened);
        }
        // A box is seen to be cut or to spill only on the sides where its own edge shows.
        var boxSides = replaced ? SIDES : edges ? Object.keys(edges) : [];
        if (!isRoot && boxSides.length) {
          check({
            el: el, source: el, type: type === 'text' ? 'box' : type, rects: [rect], sides: boxSides, style: style,
            margins: {
              left: parseFloat(style.marginLeft), right: parseFloat(style.marginRight),
              top: parseFloat(style.marginTop), bottom: parseFloat(style.marginBottom)
            },
            clip: outerClip, bounds: outerBounds, block: mine.block, layer: mine.layer,
            pinned: mine.pinned, turn: mine.turn
          });
        }
        for (var b = 0; !mine.marked && b < boxes.length; b++) {
          var seen = clipTo(boxes[b], boxClip);
          if (seen) {
            items.push({
              el: el, source: el, rect: seen, full: boxes[b], clip: boxClip, style: style,
              layer: mine.layer, svg: null, type: type, pinned: mine.pinned, turn: mine.turn
            });
          }
        }
      }

      // A positioned box is the containing block of its absolute descendants. One that holds its fixed
      // descendants too shares its clip with them from here down.
      var establishesBlock = holdsFixedInside(style);
      if (style.position !== 'static' || establishesBlock) {
        mine.absClip = mine.clip;
        mine.absBounds = mine.bounds;
      }
      if (establishesBlock) {
        mine.fixedClip = mine.clip;
        mine.fixedBounds = mine.bounds;
        mine.holdsFixed = true;
        mine.fixedPinned = mine.pinned;
      }
      // What a replaced element draws is its own affair, save for the text of an inline svg, whose
      // labels are compared with each other and measured against the edge of the svg.
      if (tagOf(el) === 'SVG') {
        mine.svg = el;
        mine.clip = outerClip;
        if (clipsOrScrolls(style.overflowX)) {
          mine.clip = clipTo(rect, outerClip) || box(0, 0, 0, 0);
          mine.bounds = { el: el, sides: clipSides(rect), prev: outerBounds };
        }
      } else if (replaced) {
        mine.skip = true;
      }
      el = walker.nextNode();
    }

    // A dialog holds the page still while it is open, and what is below the window waits behind it.
    view.stuck = /hidden|clip/.test(windowStyle.overflowY) && !isPageBehind;
    var reported = new Map();
    checks.forEach(function (item) { checkBounds(item, view, reported, out); });

    return {
      doc: doc, win: win, view: view, faults: out, info: info, items: items, grounds: grounds,
      shortened: shortened, scrollers: scrollers, clippingBody: clippingBody, drawn: drawn
    };
  }

  function uiCaptureGeometry(root) {
    var page = measure(root);
    checkOverlap(page.items, page.faults);
    return page.faults;
  }

  function uiCaptureReport(options) {
    var page = measure();
    var lists = {
      covered: coveredBy(page),
      alignment: strayBlocks(page).concat(strayNumbers(page)),
      truncated: Array.from(page.shortened, function (el) {
        return { locator: locator(el), detail: 'shortened with an ellipsis' };
      })
    };
    return reportFrom([page.win.innerWidth, page.win.innerHeight], contentSize(page), lists, PROBE_VERSION, options);
  }

  // The size at which nothing would scroll or be out of reach below the window: the page's own, and on
  // each axis what the inner scroller, or the body that clips, hiding the most still holds back.
  function contentSize(page) {
    var root = page.doc.documentElement;
    var hiddenX = 0;
    var hiddenY = 0;
    page.scrollers.concat(page.clippingBody || []).forEach(function (el) {
      var x = el.scrollWidth - el.clientWidth;
      var y = el.scrollHeight - el.clientHeight;
      // Both numbers are rounded, so a box that fits can differ by one.
      if (x > TOLERANCE) hiddenX = Math.max(hiddenX, x);
      if (y > TOLERANCE) hiddenY = Math.max(hiddenY, y);
    });
    var reach = page.view.height + round(page.view.below);
    return [root.scrollWidth + hiddenX, Math.max(root.scrollHeight + hiddenY, reach)];
  }

  // Adds the block whose ellipsis stands for part of these text boxes.
  function noteShortened(rects, bounds, block, win, shortened) {
    for (var bound = bounds; bound; bound = bound.prev) {
      if (bound.lift || !(bound.clamped || (bound.ellipsis && bound.el === block))) continue;
      var el = bound.el;
      if (bound.clamped && el.scrollHeight > el.clientHeight + TOLERANCE) shortened.add(el);
      if (!bound.ellipsis || el !== block || !bound.sides.right || bound.sides.right.kind === 'edge') continue;
      // The ellipsis comes where the padding starts, though the text is cut only where it ends.
      var style = win.getComputedStyle(el);
      var scale = scaleOf(el, el.getBoundingClientRect()).x;
      var left = bound.sides.left.line + parseFloat(style.paddingLeft) * scale - TOLERANCE;
      var right = bound.sides.right.line - parseFloat(style.paddingRight) * scale + TOLERANCE;
      if (rects.some(function (r) { return r.right > right || r.left < left; })) shortened.add(el);
    }
  }

  function hasGround(style) {
    if (style.backgroundClip === 'text') return false;
    return style.backgroundImage !== 'none' || !isClear(style.backgroundColor);
  }

  function isTopLayer(el, states) {
    try {
      return el.matches(states || ':modal, :popover-open');
    } catch (e) {
      return false;
    }
  }

  // Whether el is a dialog, or the backdrop of one, that a person has to leave to go on with the page.
  function holdsPageBehind(el, rect, style, isPinned, view) {
    if (el.getAttribute('aria-modal') === 'true' || isTopLayer(el, ':modal')) return true;
    return isPinned && hasGround(style) && style.pointerEvents !== 'none' && !(parseInt(style.zIndex, 10) < 0) &&
      isInside(box(0, 0, view.width, view.height), rect);
  }

  function hasAny(style, names) {
    return names.some(function (name) { return !!style[name] && style[name] !== 'none'; });
  }

  // Whether a box of this style is the containing block of its fixed descendants. Such a box always
  // makes a stacking context too.
  function holdsFixedInside(style) {
    return hasAny(style, ['transform', 'translate', 'rotate', 'scale', 'perspective', 'filter', 'backdropFilter']) ||
      /\b(transform|translate|rotate|scale|perspective|filter)\b/.test(style.willChange || '') ||
      /\b(paint|layout|strict|content)\b/.test(style.contain || '');
  }

  // Where el's in-flow content is painted, as CSS stacking orders it: one step per positioned box or
  // stacking context around it. A positioned box with no z-index is a step, but what is positioned
  // inside it takes its place in the context outside.
  function stackingOf(el, win, memo) {
    if (!el) return { context: [], steps: [] };
    if (memo.has(el)) return memo.get(el);
    var outer = stackingOf(el.parentElement, win, memo);
    var style = win.getComputedStyle(el);
    var positioned = style.position !== 'static';
    var onTop = isTopLayer(el);
    var layered = positioned || (el.parentElement && /flex|grid/.test(win.getComputedStyle(el.parentElement).display));
    var z = layered && style.zIndex !== 'auto' ? parseInt(style.zIndex, 10) : 0;
    var makesContext = onTop || /fixed|sticky/.test(style.position) || (layered && style.zIndex !== 'auto') ||
      parseFloat(style.opacity) < 1 || style.isolation === 'isolate' ||
      holdsFixedInside(style) || hasAny(style, ['clipPath', 'maskImage']) ||
      (style.mixBlendMode && style.mixBlendMode !== 'normal') ||
      /\bopacity\b/.test(style.willChange || '');
    var found = outer;
    if (positioned || makesContext) {
      var steps = outer.context.concat([{ z: onTop ? Infinity : z, el: el }]);
      found = { context: makesContext ? steps : outer.context, steps: steps };
    }
    memo.set(el, found);
    return found;
  }

  function isPaintedOver(a, b, win, memo) {
    var over = stackingOf(a, win, memo).steps;
    var under = stackingOf(b, win, memo).steps;
    for (var i = 0; i < over.length || i < under.length; i++) {
      if (!over[i]) return under[i].z < 0;
      if (!under[i]) return over[i].z >= 0;
      if (over[i].el === under[i].el) continue;
      if (over[i].z !== under[i].z) return over[i].z > under[i].z;
      return !!(under[i].el.compareDocumentPosition(over[i].el) & 4);
    }
    return false;
  }

  // What a cover can hide in item: its words, a form field, or the icon that is a button's or a
  // link's face. Null when it is none of them.
  function coverTarget(item) {
    if (item.type === 'text') {
      var unseen = isClear(item.style.color) && item.style.backgroundClip !== 'text';
      return unseen ? null : { kind: 'text', el: item.el, rect: inkOf(item) };
    }
    if (item.type !== 'replaced') return null;
    if (/^(INPUT|SELECT|TEXTAREA)$/.test(tagOf(item.el))) return { kind: 'field', el: item.el, rect: item.rect };
    var control = item.el.closest('button, a, summary, [role="button"]');
    return control ? { kind: 'icon', el: control, rect: item.rect } : null;
  }

  // The box of what item draws, or null when none of it shows. Measured once, since every pair asks for it.
  function inkOf(item) {
    if (item.ink === undefined) {
      item.ink = item.type === 'text' ? clipTo(inkRects(item, [item.full])[0], item.clip) : item.rect;
    }
    return item.ink;
  }

  // The box that carries one drawn box over target: the outermost layer around it that does not hold
  // the target too, as long as the drawn box lies inside that layer.
  function coverOf(box, target, info) {
    var cover = null;
    for (var layer = box.layer; layer && !layer.contains(target.el); layer = layer.parentElement && info.get(layer.parentElement).layer) {
      if (!cover || isInside(box.rect, layer.getBoundingClientRect())) cover = layer;
    }
    return cover;
  }

  // The same for a coloured box that no layer carries over target: the outermost positioned box or
  // stacking context around it. Null for a pair checkOverlap reports, and for a target in a fixed or
  // sticky layer of its own, which the page only scrolls past.
  function raisedCoverOf(box, item, target, win, memo) {
    if (box.type !== 'paint' && box.type !== 'ground') return null;
    if (box.type === 'paint' && comparable(box, item)) return null;
    if (item.layer && item.layer !== box.layer && win.getComputedStyle(item.layer).position !== 'absolute') return null;
    var cover = null;
    for (var el = box.el; el && !el.contains(target.el); el = el.parentElement) {
      var step = stackingOf(el, win, memo).steps.slice(-1)[0];
      if (step && step.el === el && (!cover || isInside(box.rect, el.getBoundingClientRect()))) cover = el;
    }
    return cover;
  }

  function hidesTarget(target, hit) {
    if (target.kind === 'text') return true;
    if (target.kind === 'field') return hit.height >= target.rect.height / 2;
    // A count or a dot on an icon's corner leaves its middle in sight.
    var x = (target.rect.left + target.rect.right) / 2;
    var y = (target.rect.top + target.rect.bottom) / 2;
    return x > hit.left && x < hit.left + hit.width && y > hit.top && y < hit.top + hit.height;
  }

  // A field's own label, or an icon or a button placed inside the field.
  function belongsToField(cover, position, target) {
    if (target.kind !== 'field') return false;
    var labelled = Array.prototype.some.call(target.el.labels || [], function (label) {
      return label.contains(cover) || cover.contains(label);
    });
    if (labelled) return true;
    // An svg has no offsetParent, and a box in the flow is placed by its parent.
    var holder = (position === 'absolute' && cover.offsetParent) || cover.parentElement;
    return position !== 'fixed' && !!holder && holder !== cover.ownerDocument.body && holder.contains(target.el) &&
      isInside(cover.getBoundingClientRect(), target.rect);
  }

  // A bar along the top or bottom of the window hides rows only until they are scrolled clear of it.
  function scrollsClear(cover, target, page) {
    var bar = cover.getBoundingClientRect();
    if (bar.width < page.view.width / 2 || bar.height > page.view.height / 2) return false;
    var atTop = bar.top <= TOLERANCE;
    if (!atTop && bar.bottom < page.view.height - TOLERANCE) return false;
    var above = 0;
    var below = 0;
    for (var el = target.el; el; el = el.parentElement) {
      var isRoot = el === page.doc.documentElement;
      if (!isRoot && page.win.getComputedStyle(el).position === 'fixed') break;
      if (isRoot ? page.view.stuck : page.scrollers.indexOf(el) < 0) continue;
      var top = isRoot ? page.view.scrollY : el.scrollTop;
      above += top;
      below += el.scrollHeight - el.clientHeight - top;
    }
    return atTop ? bar.bottom - target.rect.top <= above + TOLERANCE : target.rect.bottom - bar.top <= below + TOLERANCE;
  }

  // Absolute and fixed boxes, and coloured ones in the flow, that hide words or a control: one entry
  // for each, naming what it hides most of.
  function coveredBy(page) {
    var memo = new Map();
    var covers = new Map();
    // Content parked out of the window can meet other parked content there, unseen.
    var boxes = page.items.concat(page.grounds).filter(function (one) {
      return (one.layer || one.type === 'paint' || one.type === 'ground') && !whollyOut(one.rect, page.view, one.pinned);
    });
    if (!boxes.length) return [];
    page.items.forEach(function (item) {
      var target = coverTarget(item);
      if (!target || !target.rect || whollyOut(target.rect, page.view, item.pinned)) return;
      boxes.forEach(function (box) {
        var ink = inkOf(box);
        var hit = ink && crossing(ink, target.rect);
        if (!hit) return;
        var cover = coverOf(box, target, page.info) || raisedCoverOf(box, item, target, page.win, memo);
        if (!cover) return;
        var position = page.win.getComputedStyle(cover).position;
        if (position === 'sticky' || !hidesTarget(target, hit) || !isPaintedOver(box.el, item.el, page.win, memo)) return;
        if (belongsToField(cover, position, target) || scrollsClear(cover, target, page)) return;
        var found = covers.get(cover);
        if (!found) covers.set(cover, (found = { area: 0, targets: new Set() }));
        found.targets.add(target.el);
        if (hit.width * hit.height <= found.area) return;
        found.area = hit.width * hit.height;
        found.detail = 'covers ' + (target.kind === 'text' ? 'text of ' : 'the control ') + locator(target.el) +
          ' by ' + sizeText(hit);
      });
    });
    return Array.from(covers, function (pair) {
      return { locator: locator(pair[0]), detail: pair[1].detail + andMore(pair[1].targets.size) };
    });
  }

  function strayBlocks(page) {
    var families = new Map();
    page.drawn.forEach(function (one) {
      var parent = one.el.parentElement;
      if (!parent || one.el === page.doc.body || /^inline|^table-cell/.test(one.style.display)) return;
      if (one.style.float !== 'none' || /absolute|fixed/.test(one.style.position)) return;
      if (!families.has(parent)) families.set(parent, []);
      families.get(parent).push(one);
    });
    var out = [];
    families.forEach(function (family, parent) {
      if (family.length <= PEERS_MIN) return;
      var stray = strayBlock(family);
      if (!stray || isPlacedAcross(stray.one, parent, page.win)) return;
      out.push({ locator: locator(stray.one.el), detail: stray.detail });
    });
    return out;
  }

  // Whether a block is centred in its parent or set against its far side, where a left edge of its
  // own says nothing.
  function isPlacedAcross(one, parent, win) {
    var style = win.getComputedStyle(parent);
    if (/flex|grid/.test(style.display) &&
        /end|right/.test([style.alignItems, style.justifyItems, one.style.alignSelf, one.style.justifySelf].join(' '))) {
      return true;
    }
    var rect = parent.getBoundingClientRect();
    var scale = scaleOf(parent, rect).x;
    var before = one.rect.left - rect.left - (parseFloat(style.borderLeftWidth) + parseFloat(style.paddingLeft)) * scale;
    var after = rect.right - (parseFloat(style.borderRightWidth) + parseFloat(style.paddingRight)) * scale - one.rect.right;
    return isCentred(before, after);
  }

  // Numbers at the same place in sibling rows are a column.
  function strayNumbers(page) {
    var columns = new Map();
    page.drawn.forEach(function (one) {
      if (one.el.firstElementChild || !NUMBER.test(one.el.textContent.trim())) return;
      var rects = ownTextRects(one.el, page.doc);
      if (rects.length !== 1) return;
      var path = '';
      for (var row = one.el, depth = 0; row.parentElement && row !== page.doc.body && depth < 4; row = row.parentElement, depth++) {
        var rows = row.parentElement;
        if (!columns.has(rows)) columns.set(rows, {});
        var byPath = columns.get(rows);
        (byPath[path] = byPath[path] || []).push({ el: one.el, rect: rects[0] });
        path = Array.prototype.indexOf.call(rows.children, row) + '/' + path;
      }
    });
    var out = [];
    var told = new Set();
    columns.forEach(function (byPath) {
      Object.keys(byPath).forEach(function (path) {
        var stray = strayNumber(byPath[path]);
        if (!stray || told.has(stray.one.el)) return;
        told.add(stray.one.el);
        out.push({ locator: locator(stray.one.el), detail: stray.detail });
      });
    });
    return out;
  }

  function isClear(colour) {
    // Computed colours put a zero alpha last, as rgba(r, g, b, 0) or color(... / 0).
    return /^transparent$|^rgba\(.*,\s*0\)$|\/\s*0\)$/.test(colour);
  }

  function hasVisibleShadow(style) {
    if (!style.boxShadow || style.boxShadow === 'none') return false;
    var colours = style.boxShadow.match(/[a-z]+\([^)]*\)/g) || [];
    return colours.some(function (colour) { return !isClear(colour); });
  }

  // The sides on which a person can see where el's box ends, each as the coordinate content must
  // not pass, or null when no side shows. A ground of the colour already behind it shows nothing.
  function visibleEdges(el, rect, style, groundBehind) {
    var scale = scaleOf(el, rect);
    var filled = hasVisibleShadow(style) ||
      (style.backgroundImage !== 'none' && style.backgroundClip !== 'text') ||
      (!isClear(style.backgroundColor) && style.backgroundColor !== groundBehind);
    // Collapsed borders are shared, so half of each lies outside the box that declares it.
    var collapsed = style.borderCollapse === 'collapse' && /^table/.test(style.display);
    var edges = null;
    SIDES.forEach(function (side) {
      var name = 'border' + side.charAt(0).toUpperCase() + side.slice(1);
      var width = parseFloat(style[name + 'Width']) || 0;
      var ruled = width > 0 && !isClear(style[name + 'Color']);
      if (!ruled && !filled) return;
      edges = edges || {};
      var inset = ruled && !collapsed ? width * (side === 'left' || side === 'right' ? scale.x : scale.y) : 0;
      edges[side] = rect[side] + (side === 'left' || side === 'top' ? inset : -inset);
    });
    return edges;
  }

  // What el's box does to content on each side: 'clip' hides what passes the line, 'scroll' keeps
  // it reachable, 'edge' only shows that it passed. Returns prev itself when it does none of them.
  function boundsFor(el, rect, style, clips, edges, prev) {
    var sides = {};
    SIDES.forEach(function (side) {
      if (edges && side in edges) sides[side] = { kind: 'edge', line: edges[side] };
    });
    if (clips) {
      var clip = clipFor(el, rect, style, null);
      // Nothing scrolls back to content before the start of a scroller, which is its left and top
      // unless the direction or a reversed flex row or column turns it round.
      var plain = style.direction === 'ltr' && style.writingMode === 'horizontal-tb' && !/reverse/.test(style.flexDirection);
      SIDES.forEach(function (side) {
        var acrossX = side === 'left' || side === 'right';
        var value = acrossX ? style.overflowX : style.overflowY;
        if (!clipsOrScrolls(value)) return;
        var atStart = plain && ((side === 'left' && el.scrollLeft <= 0) || (side === 'top' && el.scrollTop <= 0));
        sides[side] = { kind: scrolls(value) && !atStart ? 'scroll' : 'clip', line: clip[side] };
      });
    }
    if (!Object.keys(sides).length) return prev;
    return {
      el: el,
      sides: sides,
      clamped: !!style.webkitLineClamp && style.webkitLineClamp !== 'none',
      // An ellipsis is drawn only for the inline content of a block, never for a flex or grid item.
      ellipsis: !!style.textOverflow && style.textOverflow !== 'clip' && !/flex|grid/.test(style.display),
      prev: prev
    };
  }

  function whollyOut(r, view, pinned) {
    return r.right <= 0 || r.left >= view.width || r.bottom + (pinned ? 0 : view.scrollY) <= 0;
  }

  // How far a coordinate on one side is out of the window. The page scrolls down to what is below
  // it, unless a fixed box pins that or the page itself does not scroll.
  function pastWindow(side, at, view, pinned) {
    if (side === 'left') return -at;
    if (side === 'right') return at - view.width;
    if (side === 'top') return -(at + (pinned ? 0 : view.scrollY));
    return pinned || view.stuck ? at - view.height : 0;
  }

  // Whether what is below the window waits there to be brought in, as a closed sheet does: a box
  // around it is moved or placed wholly below, and not merely laid out in one that runs that far.
  function isParkedBelow(item, view) {
    var body = item.el.ownerDocument.body;
    for (var el = item.el; el && el !== body && el.parentElement; el = el.parentElement) {
      if (el.getBoundingClientRect().top >= view.height) {
        var style = item.el.ownerDocument.defaultView.getComputedStyle(el);
        if (el === item.pinned || style.transform !== 'none' || (style.translate && style.translate !== 'none')) return true;
        var holder = el.offsetParent;
        if (style.position === 'absolute' &&
            (!holder || holder === body || holder.getBoundingClientRect().bottom <= view.height)) return true;
      }
      if (el === item.pinned) return false;
    }
    return false;
  }

  // The fault one side of one box of item has, or null. It follows the bounds outwards to the first
  // clip or visible edge the box passes; a bound that holds the box settles the side, since that
  // bound's own box is measured in its turn.
  function faultAt(item, rect, side, view) {
    var at = rect[side];
    var isText = item.type === 'text';
    // The tip of a descender under a tightly set heading is no fault a person sees.
    var slack = isText && (side === 'top' || side === 'bottom') ? Math.max(TOLERANCE, 0.06 * (rect.bottom - rect.top)) : TOLERANCE;
    var lift = null;
    var hasOwnGround = false;
    var spill = null;
    for (var bound = item.bounds; bound; bound = bound.prev) {
      if (bound.lift) {
        if (lift !== 'free') lift = bound.lift;
        if (bound.ground && pastLine(side, at, bound.ground[side]) <= slack) hasOwnGround = true;
        continue;
      }
      var limit = bound.sides[side];
      if (!limit) continue;
      var past = pastLine(side, at, limit.line);
      if (limit.kind === 'edge') {
        if (spill || lift === 'free' || (lift && !isText)) continue;
        if (past <= slack) return null;
        // A placed label's own ground cuts the edge behind its words, as in the gap of a field's border.
        if (hasOwnGround) continue;
        // Placed text standing clear of a box is a caption of it; only text across its edge spills.
        var clear = pastLine(side, rect[OPPOSITE[side]], limit.line) >= 0;
        if (lift && clear) continue;
        // A negative margin pulls a picture or a box over the edge on purpose.
        if (!isText && item.margins[side] < 0) continue;
        spill = { kind: 'overflow', past: past, by: bound.el, side: side, line: limit.line, clear: clear };
      } else if (past > slack) {
        var shortened = limit.kind === 'clip' && (
          (bound.clamped && side === 'bottom') ||
          (bound.ellipsis && bound.el === item.block && (side === 'left' || side === 'right')));
        // An empty painted box placed over the edge of a clip is decoration.
        var decoration = lift && item.type === 'paint';
        if (limit.kind === 'clip' && !shortened && !decoration) {
          return { kind: 'clipping', past: past, by: bound.el, side: side };
        }
        at = limit.line;
      }
    }
    if (spill) return spill;
    var out = pastWindow(side, at, view, item.pinned);
    if (out <= TOLERANCE) return null;
    if (side === 'bottom' && ((lift && item.type === 'paint') || isParkedBelow(item, view))) return null;
    return { kind: 'offscreen', past: out, by: null, side: side };
  }

  // The boxes cut down to the ink of the item's own words: a line's box is taller than its glyphs, so in
  // a tight container it passes an edge that no glyph reaches. Turned text keeps its boxes.
  function inkRects(item, rects) {
    var el = item.source;
    var style = item.style;
    if (style.writingMode !== 'horizontal-tb') return rects;
    if (item.turn && !(isLevel(item.turn) && item.turn.d > 0)) return rects;
    var context = el.ownerDocument.createElement('canvas').getContext('2d');
    if (!context) return rects;
    var words = '';
    for (var n = el.firstChild; n; n = n.nextSibling) if (n.nodeType === 3) words += n.nodeValue;
    if (style.textTransform === 'uppercase') words = words.toUpperCase();
    context.font = style.font || [style.fontStyle, style.fontWeight, style.fontSize, style.fontFamily].join(' ');
    var m = context.measureText(words);
    var full = m.fontBoundingBoxAscent + m.fontBoundingBoxDescent;
    if (!(full > 0)) return rects;
    var above = Math.max(0, m.fontBoundingBoxAscent - m.actualBoundingBoxAscent) / full;
    var below = Math.max(0, m.fontBoundingBoxDescent - m.actualBoundingBoxDescent) / full;
    return rects.map(function (r) {
      return box(r.left, r.top + above * r.height, r.right, r.bottom - below * r.height);
    });
  }

  // The worst fault of each kind over an item's boxes.
  function faultsOf(item, rects, view) {
    var worst = {};
    rects.forEach(function (rect) {
      item.sides.forEach(function (side) {
        var fault = faultAt(item, rect, side, view);
        if (fault) fault.rect = rect;
        keepWorst(worst, fault);
      });
    });
    return worst;
  }

  // The outermost ancestor out of the window on the same side, so that one wide block is one entry
  // and not one for each line in it.
  function outermostOut(el, side, view, pinned) {
    var body = el.ownerDocument.body;
    var found = el;
    for (var up = el.parentElement; up && up !== body && up !== el.ownerDocument.documentElement; up = up.parentElement) {
      // A box around a fixed one scrolls with the page, so its top and bottom say nothing of it.
      if (found === pinned && (side === 'top' || side === 'bottom')) break;
      if (pastWindow(side, up.getBoundingClientRect()[side], view, pinned) <= TOLERANCE) break;
      found = up;
    }
    return found;
  }

  // The outermost ancestor standing wholly past the edge el spilled over, so that a group pushed out
  // of its box is one entry.
  function outermostSpilled(el, fault) {
    var found = el;
    for (var up = el.parentElement; up && up !== fault.by; up = up.parentElement) {
      if (pastLine(fault.side, up.getBoundingClientRect()[OPPOSITE[fault.side]], fault.line) < 0) break;
      found = up;
    }
    return found;
  }

  // Reports an item that is cut, spilled or out of the window where a person sees it.
  function checkBounds(item, view, reported, out) {
    if (!item.rects.some(function (r) { return isLargeEnough(clipTo(r, item.clip)); })) return;
    // Content parked wholly out of the window, by its position or by a text indent, is a hiding idiom.
    if (item.rects.every(function (r) { return whollyOut(r, view, item.pinned); }) &&
        (item.layer || !whollyOut(item.el.getBoundingClientRect(), view, item.pinned))) return;

    var faults = faultsOf(item, item.rects, view);
    if (item.type === 'text' && Object.keys(faults).length) {
      faults = faultsOf(item, inkRects(item, item.rects), view);
    }
    ['overflow', 'clipping', 'offscreen'].forEach(function (kind) {
      var fault = faults[kind];
      if (!fault) return;
      var el = item.el;
      if (kind === 'offscreen') {
        el = outermostOut(el, fault.side, view, item.pinned);
        if (fault.side === 'bottom') view.below = Math.max(view.below, fault.past);
      } else if (fault.clear) el = outermostSpilled(el, fault);
      var told = reported.get(el) || [];
      if (told.indexOf(kind) >= 0) return;
      reported.set(el, told.concat(kind));
      var entry = { kind: kind, locator: locator(el) };
      var place = fault.by ? locator(fault.by) : 'viewport ' + view.width + 'x' + view.height;
      entry.detail = faultText(item.type, fault.rect, fault, place);
      out.push(entry);
    });
  }

  // Whether two items are ever a fault when they cross. A painted box counts only against text it
  // cuts across: over other paint it is decoration, and around a label it is the label's ground.
  function comparable(a, b) {
    if (a.el === b.el || a.layer !== b.layer || a.svg !== b.svg) return false;
    if (a.type === 'paint' || b.type === 'paint') {
      if (a.type !== 'text' && b.type !== 'text') return false;
      return a.type === 'paint' ? !isInside(b.rect, a.rect) : !isInside(a.rect, b.rect);
    }
    return !(a.type === 'text' && b.type === 'text' && isSlanted(a.turn) && isSlanted(b.turn));
  }

  // An element and one inside it cross only when an icon or a painted box stands on its parent's
  // own words. Two lines of one paragraph set tight cross by a sliver, so half a height is asked for.
  function nestedFault(a, b, hit) {
    if (a.type === b.type) return false;
    return hit.height >= Math.min(a.rect.height, b.rect.height) / 2;
  }

  // Content boxes that cross in one layer. A box in an absolute, fixed or sticky layer is compared
  // only with others in that layer, so menus, tooltips and pinned bars over the page are not reported.
  function checkOverlap(items, out) {
    var serials = new Map();
    function serial(el) {
      if (!serials.has(el)) serials.set(el, serials.size);
      return serials.get(el);
    }
    items.sort(function (a, b) {
      return a.rect.left - b.rect.left;
    });
    var reported = new Set();
    for (var i = 0; i < items.length; i++) {
      var a = items[i];
      for (var j = i + 1; j < items.length; j++) {
        var b = items[j];
        if (b.rect.left >= a.rect.right - OVERLAP_MIN) break;
        if (!comparable(a, b)) continue;
        var hit = crossing(a.rect, b.rect);
        if (!hit) continue;
        var areWords = a.type === 'text' && b.type === 'text';
        var boxA = areWords ? inkOf(a) : a.rect;
        var boxB = areWords ? inkOf(b) : b.rect;
        // Lines set tight cross though their glyphs stand clear of each other. Glyphs that meet at all
        // are a fault once the lines cross.
        hit = boxA && boxB && clipTo(boxA, boxB);
        if (!hit) continue;
        if ((a.el.contains(b.el) || b.el.contains(a.el)) && !nestedFault(a, b, hit)) continue;
        var key = serial(a.el) < serial(b.el) ? serial(a.el) + ':' + serial(b.el) : serial(b.el) + ':' + serial(a.el);
        if (reported.has(key)) continue;
        reported.add(key);
        out.push({
          kind: 'overlap',
          locator: locator(a.el) + ' | ' + locator(b.el),
          detail: crossText(boxA, boxB, hit)
        });
      }
    }
  }

  global.uiCaptureGeometry = uiCaptureGeometry;
  global.uiCaptureReport = uiCaptureReport;
})(typeof window !== 'undefined' ? window : this);
