.pragma library

// Layout check of a QML item tree for the ui-capture contract. Load the window at its declared size,
// let its animations settle, then: import "geometry-walker.js" as Walker, and call
// Walker.walk(rootItem, { must_fit: false, theme: "dark" }), whose options may be left out.
// Its geometry is the state's geometry.json array, [{kind, locator, detail}] with kind overflow,
// clipping, overlap or offscreen, empty when clean. Its report is the state's capture.json object
// without its errors, which only the capture command can collect.
//
// It reads item properties only and changes nothing. An item whose captureOverlay property is
// truthy is a deliberate overlay and is left out with everything in it. A Popup is no item, so mark
// its background and its contentItem. What a Canvas, a Shape or a shader draws is not measured.

// Raise it with every change to what is reported, so that a stale copy in a project shows.
var WALKER_VERSION = 'qml-2';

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

// A box at least this opaque hides what is under it.
var OPAQUE_MIN = 0.9;
// How far glyphs reach above and below their baseline, as shares of the font's pixel size.
var INK_ABOVE = 0.76;
var INK_BELOW = 0.24;
// The share of a line that may stand above or below a text's own box unreported.
var UNSEEN_SPILL = 0.15;

// Values of Text.elide, Image.status, Image.fillMode, ListView.headerPositioning and the alignments.
// A library script cannot name the QtQuick types that hold them.
var ELIDE_NONE = 3;
var IMAGE_READY = 1;
var ASPECT_FIT = 1;
var INLINE = 0;
var ALIGN_END = { 2: true, 64: true };
var ALIGN_MIDDLE = { 4: true, 128: true };

function walk(root, options) {
    var page = {
        root: root,
        view: box(0, 0, root.width, root.height),
        names: {},
        geometry: [],
        reported: {},
        texts: [],
        boxes: [],
        numbers: [],
        families: [],
        truncated: [],
        scrollers: [],
        painted: 0
    };
    countNames(root, page.names);
    visit(root, {
        opacity: 1, ground: null, clip: null, bounds: null, layer: null, scrollers: []
    }, page);
    checkOverlap(page);
    return { geometry: page.geometry, report: reportOf(page, options) };
}

function reportOf(page, options) {
    var lists = {
        covered: coveredBy(page),
        alignment: strayBlocks(page).concat(strayNumbers(page)),
        truncated: page.truncated
    };
    return reportFrom([round(page.view.width), round(page.view.height)], contentSize(page), lists, WALKER_VERSION, options);
}

// ---- Boxes, all in the root item's coordinates ----

function mapped(item, x, y, width, height, root) {
    var r = item.mapToItem(root, x, y, width, height);
    return box(r.x, r.y, r.x + r.width, r.y + r.height);
}

function rectOf(item, root) {
    return mapped(item, 0, 0, item.width, item.height, root);
}

// A slanted label's box is mostly empty corners, so two such boxes can cross while the glyphs do not.
function isSlanted(item, root) {
    var from = item.mapToItem(root, 0, 0);
    var to = item.mapToItem(root, 100, 0);
    return Math.abs(to.x - from.x) > 1 && Math.abs(to.y - from.y) > 1;
}

// ---- What an item is, told by the properties it has ----

function isFlickable(item) {
    return item.contentX !== undefined && item.originY !== undefined && item.flickableDirection !== undefined;
}

// A wheel or a carousel, whose items turn into sight along a path.
function isPathView(item) {
    return item.pathItemCount !== undefined && item.offset !== undefined;
}

function isScrollBar(item) {
    return item.minimumSize !== undefined && item.position !== undefined && item.orientation !== undefined;
}

function isField(item) {
    return typeof item.positionToRectangle === 'function' && item.contentWidth !== undefined;
}

function isText(item) {
    return (item.truncated !== undefined && item.elide !== undefined && item.contentWidth !== undefined) || isField(item);
}

// An unset gradient reads undefined, so it is no part of the test.
function isRectangle(item) {
    return item.radius !== undefined && item.border && item.border.width !== undefined &&
        item.color !== undefined && item.color.a !== undefined;
}

function isReadyImage(item) {
    return item.source !== undefined && item.status === IMAGE_READY &&
        (item.fillMode !== undefined || item.horizontalTileMode !== undefined);
}

// How opaque a rectangle's fill is, by its most transparent part.
function fillAlpha(item) {
    if (!item.gradient) return item.color.a;
    var stops = item.gradient.stops;
    if (!stops || !stops.length) return 1;
    var least = 1;
    for (var i = 0; i < stops.length; i++) least = Math.min(least, stops[i].color.a);
    return least;
}

function isFilled(item) {
    return !!item.gradient || item.color.a > 0;
}

// A border nobody set reads as 1 px of black though none is drawn, so exactly that is not counted.
function borderWidth(item) {
    var border = item.border;
    if (!(border.width > 0) || border.color.a === 0) return 0;
    return border.width === 1 && String(border.color) === '#000000' ? 0 : border.width;
}

// ---- Locators ----

function countNames(item, names) {
    if (item.objectName) names['$' + item.objectName] = (names['$' + item.objectName] || 0) + 1;
    for (var i = 0; i < item.children.length; i++) countNames(item.children[i], names);
}

function indexIn(parent, item) {
    for (var i = 0; i < parent.children.length; i++) if (parent.children[i] === item) return i;
    return -1;
}

function typeName(item) {
    return String(item).replace(/\(.*$/, '').replace(/_QML(TYPE)?_\d+$/, '').replace(/^QQuick(?=[A-Z])/, '');
}

// An item's objectName when no other item has it, else the path to it from the nearest ancestor
// with such a name, or from the root: each step its name or type and its index in parent.children.
function locator(item, page) {
    var parts = [];
    for (var at = item; at; at = at.parent) {
        if (at.objectName && page.names['$' + at.objectName] === 1) {
            parts.unshift(at.objectName);
            break;
        }
        var name = at.objectName || typeName(at);
        if (at === page.root || !at.parent) {
            parts.unshift(name);
            break;
        }
        parts.unshift(name + '[' + indexIn(at.parent, at) + ']');
    }
    return parts.join(' > ');
}

function isWithin(item, ancestor) {
    for (var at = item; at; at = at.parent) if (at === ancestor) return true;
    return false;
}

function add(page, kind, where, detail) {
    var key = kind + ' ' + where;
    if (page.reported[key]) return;
    page.reported[key] = true;
    page.geometry.push({ kind: kind, locator: where, detail: detail });
}

// ---- The walk ----

// Visits item and what is in it, in the order they are painted. Returns whether any of it is drawn.
// outer is what the ancestors leave it: their opacity, the colour behind it, the visible box their
// clips leave (null when none clips), the bounds its content is measured against, innermost first,
// the pinned part it belongs to (its layer), and the flickables that scroll it.
function visit(item, outer, page) {
    var isRoot = item === page.root;
    if (!isRoot && (!item.visible || item.captureOverlay || isScrollBar(item))) return false;
    var opacity = outer.opacity * (isRoot ? 1 : item.opacity);
    if (opacity < 0.01) return false;

    var rect = rectOf(item, page.root);
    var rectangle = isRectangle(item);
    var filled = rectangle && isFilled(item);
    var edges = rectangle ? visibleEdges(item, rect, outer.ground, page) : null;
    var inner = {
        opacity: opacity,
        ground: filled ? colourOf(item) : outer.ground,
        clip: outer.clip,
        bounds: edges ? { item: item, sides: edges, prev: outer.bounds } : outer.bounds,
        layer: outer.layer,
        scrollers: outer.scrollers
    };
    if (item.clip && !isRoot) {
        inner.clip = clipTo(rect, outer.clip) || box(0, 0, 0, 0);
        if (isPathView(item)) inner.bounds = { item: item, sides: endlessSides(rect), prev: inner.bounds };
        else if (!isFlickable(item)) inner.bounds = { item: item, sides: clipSides(rect), prev: inner.bounds };
    }

    var children = [];
    for (var i = 0; i < item.children.length; i++) children.push({ item: item.children[i], index: i });
    children.sort(function (a, b) { return a.item.z - b.item.z || a.index - b.index; });

    var family = [];
    function visitChild(child) {
        if (!visit(child, stateFor(child, item, rect, inner, page), page)) return;
        var at = rectOf(child, page.root);
        family.push({ item: child, rect: at });
        // A rectangle laid under its siblings to fill their parent is their ground, as a control's
        // background is its content's.
        if (!isRectangle(child) || !isFilled(child) || child.children.length) return;
        if (!isLargeEnough(rect) || !isInside(rect, at)) return;
        var sides = visibleEdges(child, at, inner.ground, page);
        if (sides) inner.bounds = { item: child, sides: sides, prev: inner.bounds };
        inner.ground = colourOf(child);
    }
    children.forEach(function (one) { if (one.item.z < 0) visitChild(one.item); });
    var order = ++page.painted;
    var entry = null;
    if (rectangle && !isRoot) {
        entry = { item: item, rect: rect, type: 'box', order: order, layer: outer.layer, scrollers: outer.scrollers };
        if (edges) checkBounds(entry, Object.keys(edges), outer, page);
    } else if (isReadyImage(item)) {
        entry = {
            item: item, rect: imageRect(item, page.root), type: 'image', order: order,
            layer: outer.layer, scrollers: outer.scrollers
        };
        checkBounds(entry, SIDES, outer, page);
    } else if (isText(item)) {
        entry = measureText(item, order, opacity, outer, page);
    }
    children.forEach(function (one) { if (one.item.z >= 0) visitChild(one.item); });

    if (family.length > PEERS_MIN) page.families.push({ parent: rect, blocks: family });
    if (rectangle && !isRoot && filled) {
        // One holding nothing is a swatch, a bar or a dot; one holding something is a panel.
        if (!family.length) entry.type = 'paint';
        entry.opaque = opacity * fillAlpha(item) >= OPAQUE_MIN;
    }
    if (entry && entry.type !== 'text' && (filled || entry.type === 'image')) {
        entry.seen = clipTo(clipTo(entry.rect, outer.clip), page.view);
        if (entry.seen) page.boxes.push(entry);
    }
    return !!edges || filled || (!!entry && entry.type !== 'box') || family.length > 0;
}

// What the children of item are given: a flickable scrolls its contentItem and pins the rest, and
// a list pins the headers and section labels it keeps in sight.
function stateFor(child, item, rect, inner, page) {
    var state = {
        opacity: inner.opacity, ground: inner.ground, clip: inner.clip, bounds: inner.bounds,
        layer: inner.layer, scrollers: inner.scrollers
    };
    if (isFlickable(item)) {
        if (child !== item.contentItem) {
            state.layer = child;
            return state;
        }
        var scroller = scrollerOf(item, rect, page.root);
        page.scrollers.push(scroller);
        state.scrollers = inner.scrollers.concat([scroller]);
        state.bounds = { item: item, sides: scrollSides(scroller, !!item.clip), prev: inner.bounds };
        return state;
    }
    var list = item.parent;
    if (list && item !== page.root && isFlickable(list) && item === list.contentItem && isPinned(child, list)) {
        state.layer = child;
    }
    return state;
}

function isPinned(child, list) {
    if (list.headerItem === undefined) return false;
    if (child === list.headerItem) return !!list.headerPositioning && list.headerPositioning !== INLINE;
    if (child === list.footerItem) return !!list.footerPositioning && list.footerPositioning !== INLINE;
    // A list stacks its rows at 1 and its section labels at 2.
    return child.z >= 2;
}

function endlessSides(rect) {
    var sides = {};
    SIDES.forEach(function (side) {
        var start = side === 'left' || side === 'top';
        sides[side] = { kind: 'scroll', line: rect[side], reach: start ? -Infinity : Infinity, clips: true };
    });
    return sides;
}

function colourOf(item) {
    return item.gradient ? 'gradient' : String(item.color);
}

// The sides on which a person can see where a rectangle ends, each as the coordinate content must
// not pass, or null when no side shows. A fill of the colour behind it shows nothing, and neither
// does a side that is the window's own.
function visibleEdges(item, rect, ground, page) {
    var ruled = borderWidth(item);
    if (!ruled && (!isFilled(item) || colourOf(item) === ground)) return null;
    var sides = {};
    SIDES.forEach(function (side) {
        if (pastLine(side, rect[side], page.view[side]) >= 0) return;
        var inset = side === 'left' || side === 'top' ? ruled : -ruled;
        sides[side] = { kind: 'edge', line: rect[side] + inset };
    });
    return Object.keys(sides).length ? sides : null;
}

function imageRect(item, root) {
    if (item.fillMode !== ASPECT_FIT || !(item.paintedWidth > 0)) return rectOf(item, root);
    return mapped(item, aligned(item.horizontalAlignment, item.width, item.paintedWidth),
                  aligned(item.verticalAlignment, item.height, item.paintedHeight),
                  item.paintedWidth, item.paintedHeight, root);
}

function aligned(alignment, room, size) {
    return ALIGN_END[alignment] ? room - size : ALIGN_MIDDLE[alignment] ? (room - size) / 2 : 0;
}

// ---- Flickables ----

// line is the box a flickable shows, reach the box its content can be scrolled through.
function scrollerOf(item, rect, root) {
    // An unset content size reads -1, and means the flickable's own.
    var width = item.contentWidth < 0 ? item.width : item.contentWidth;
    var height = item.contentHeight < 0 ? item.height : item.contentHeight;
    var left = item.leftMargin || 0;
    var top = item.topMargin || 0;
    var fullWidth = Math.max(item.width, width + left + (item.rightMargin || 0));
    var fullHeight = Math.max(item.height, height + top + (item.bottomMargin || 0));
    var reach = mapped(item.contentItem, item.originX - left, item.originY - top, fullWidth, fullHeight, root);
    // A list guesses its length from the rows it has made, so where it scrolls its reach has no end.
    if (item.headerItem !== undefined || item.cellHeight !== undefined) {
        if (height > item.height) reach = box(reach.left, -Infinity, reach.right, Infinity);
        if (width > item.width) reach = box(-Infinity, reach.top, Infinity, reach.bottom);
    }
    return {
        item: item, line: rect, reach: reach,
        hiddenX: fullWidth - item.width, hiddenY: fullHeight - item.height
    };
}

function scrollSides(scroller, clips) {
    var sides = {};
    SIDES.forEach(function (side) {
        sides[side] = { kind: 'scroll', line: scroller.line[side], reach: scroller.reach[side], clips: clips };
    });
    return sides;
}

// The size at which nothing would scroll: the window's, and on each axis what the flickable hiding
// the most still holds back.
function contentSize(page) {
    var hiddenX = 0;
    var hiddenY = 0;
    page.scrollers.forEach(function (one) {
        if (one.hiddenX > TOLERANCE) hiddenX = Math.max(hiddenX, one.hiddenX);
        if (one.hiddenY > TOLERANCE) hiddenY = Math.max(hiddenY, one.hiddenY);
    });
    return [round(page.view.width + hiddenX), round(page.view.height + hiddenY)];
}

// ---- Text ----

// Where item's text stands in its own coordinates, with the top and bottom of its glyphs: a line's
// box is taller than its ink, so in a tight container it passes an edge that no glyph reaches.
function textBox(item) {
    var padLeft = item.leftPadding || 0;
    var padTop = item.topPadding || 0;
    var room = item.width - padLeft - (item.rightPadding || 0);
    var tall = item.height - padTop - (item.bottomPadding || 0);
    var width = item.contentWidth;
    var height = item.contentHeight;
    var left = padLeft + aligned(item.effectiveHorizontalAlignment, room, width);
    var top = padTop + aligned(item.verticalAlignment, tall, height);
    if (isField(item)) {
        // A field scrolls a long value to its cursor, so its first character says where it starts.
        var first = item.positionToRectangle(0);
        top = first.y;
        if (width > room) left = first.x;
    }
    var found = { left: left, width: width, room: room, tall: tall, height: height, inkTop: top, inkBottom: top + height };
    var words = String(item.text);
    var size = item.font.pixelSize;
    var ascent = item.baselineOffset - top;
    var descent = height / (item.lineCount || 1) - ascent;
    if (size > 0 && ascent > 0 && descent > 0 && !/[^\x00-\x7f]/.test(words)) {
        found.inkTop += Math.max(0, ascent - INK_ABOVE * size);
        found.inkBottom -= Math.max(0, descent - (/[gjpqyQ,;()\[\]{}|\/\\@_$]/.test(words) ? INK_BELOW * size : 0));
    }
    return found;
}

// Reports what is wrong with item's text by itself and keeps it for the comparisons. Returns its
// entry, or null when nothing of it is drawn.
function measureText(item, order, opacity, outer, page) {
    if (!String(item.text) || !(item.contentWidth > 0) || item.color.a === 0) return null;
    var root = page.root;
    var at = textBox(item);
    var full = mapped(item, at.left, at.inkTop, at.width, at.inkBottom - at.inkTop, root);
    var entry = {
        item: item, type: 'text', order: order, rect: full, layer: outer.layer, scrollers: outer.scrollers,
        slanted: isSlanted(item, root), faulted: false
    };
    // The styled fields cut a long value at their own edge, though their clip property reads false.
    var scrollsInside = isField(item) && (item.clip || item.placeholderText !== undefined);
    if (item.clip || scrollsInside) entry.rect = clipTo(full, rectOf(item, root));
    if (!entry.rect) return null;
    var seen = clipTo(entry.rect, outer.clip);

    if (item.truncated) {
        if (seen) {
            page.truncated.push({
                locator: locator(item, page),
                detail: item.elide === ELIDE_NONE ? 'cut after ' + item.lineCount + ' lines' : 'shortened with an ellipsis'
            });
        }
    } else if (!scrollsInside && (item.elide === undefined || item.elide === ELIDE_NONE)) {
        var wide = at.width - at.room;
        var high = at.height - at.tall;
        // A text's own box shows no edge, so a descender's tip below it is seen by nobody.
        var slack = Math.max(TOLERANCE, UNSEEN_SPILL * at.height / (item.lineCount || 1));
        var spillsDown = high > TOLERANCE && (at.inkTop < -slack || at.inkBottom > item.height + slack);
        if (wide > TOLERANCE || spillsDown) {
            if (isLargeEnough(seen)) {
                add(page, 'overflow', locator(item, page), 'text ' + round(at.width) + 'x' + round(at.height) + ' is ' +
                    (wide > TOLERANCE ? round(wide) + 'px wider' : round(high) + 'px taller') +
                    ' than its box ' + round(item.width) + 'x' + round(item.height));
                entry.faulted = true;
            }
            // The rest is one cause with this, so only the box itself is held against the ancestors.
            entry.rect = clipTo(entry.rect, rectOf(item, root));
        }
    }
    if (entry.rect && checkBounds(entry, SIDES, outer, page)) entry.faulted = true;
    entry.rect = item.clip || scrollsInside ? clipTo(full, rectOf(item, root)) : full;

    entry.seen = clipTo(clipTo(entry.rect, outer.clip), page.view);
    if (entry.seen) page.texts.push(entry);
    if (!isField(item) && item.lineCount === 1 && NUMBER.test(String(item.text).trim())) page.numbers.push(entry);
    return entry;
}

// ---- Content that is cut, spilled or out of the window ----

// The fault one side of entry has, or null. It follows the bounds outwards to the first clip or
// visible edge the entry passes. An edge that holds it settles the side, since the box with that
// edge is measured in its turn.
function faultAt(entry, side, bounds, view) {
    var at = entry.rect[side];
    var spill = null;
    for (var bound = bounds; bound; bound = bound.prev) {
        var limit = bound.sides[side];
        if (!limit) continue;
        var past = pastLine(side, at, limit.line);
        if (limit.kind === 'edge') {
            if (spill) continue;
            if (past <= TOLERANCE) return null;
            // A badge or a tick placed across an edge is design, and so is text clear of the box.
            if (entry.type !== 'text' || pastLine(side, entry.rect[OPPOSITE[side]], limit.line) >= 0) continue;
            spill = { kind: 'overflow', past: past, by: bound.item, side: side };
        } else if (past > TOLERANCE) {
            if (limit.kind === 'clip') return { kind: 'clipping', past: past, by: bound.item, side: side };
            if (pastLine(side, at, limit.reach) <= TOLERANCE) at = limit.line;
            // No scrolling brings this part into sight.
            else if (limit.clips) return { kind: 'clipping', past: past, by: bound.item, side: side };
        }
    }
    if (spill) return spill;
    var out = pastLine(side, at, view[side]);
    return out > TOLERANCE ? { kind: 'offscreen', past: out, by: null, side: side } : null;
}

// Reports the worst fault of each kind entry has, and returns whether there was one.
function checkBounds(entry, sides, outer, page) {
    if (!isLargeEnough(clipTo(entry.rect, outer.clip))) return false;
    var worst = {};
    sides.forEach(function (side) {
        // A negative margin pulls a box over the edge on purpose.
        if (entry.type !== 'text' && entry.item.anchors[side + 'Margin'] < 0) return;
        keepWorst(worst, faultAt(entry, side, outer.bounds, page.view));
    });
    Object.keys(worst).forEach(function (kind) {
        var fault = worst[kind];
        var item = kind === 'offscreen' ? outermostOut(entry.item, fault.side, page) : entry.item;
        var place = fault.by ? locator(fault.by, page) : 'the window ' + sizeText(page.view);
        add(page, kind, locator(item, page), faultText(entry.type, entry.rect, fault, place));
    });
    return Object.keys(worst).length > 0;
}

// The outermost ancestor out of the window on the same side, so that one wide block is one entry
// and not one for each line in it.
function outermostOut(item, side, page) {
    var found = item;
    for (var up = item.parent; up && up !== page.root; up = up.parent) {
        if (up.parent && isFlickable(up.parent) && up === up.parent.contentItem) break;
        if (pastLine(side, rectOf(up, page.root)[side], page.view[side]) <= TOLERANCE) break;
        found = up;
    }
    return found;
}

// ---- Content that crosses ----

// Whether scrolling moves text clear of other while it stays in sight, so that they cross only for
// now. Where text has left an unclipped flickable, it runs under what hides it as under a clip, but
// over anything else it is a fault.
function scrollsClear(text, other, hit, hides) {
    return text.scrollers.some(function (scroller) {
        if (other.scrollers.indexOf(scroller) >= 0 || isWithin(scroller.item, other.item)) return false;
        if (!isInside(hit, scroller.line)) return hides;
        var line = scroller.line;
        var reach = scroller.reach;
        var r = text.rect;
        var o = other.rect;
        function fits(distance, room, stays) {
            return distance <= room + TOLERANCE && stays >= -TOLERANCE;
        }
        return fits(r.bottom - o.top, reach.bottom - line.bottom, r.top - (r.bottom - o.top) - line.top) ||
            fits(o.bottom - r.top, line.top - reach.top, line.bottom - r.bottom - (o.bottom - r.top)) ||
            fits(r.right - o.left, reach.right - line.right, r.left - (r.right - o.left) - line.left) ||
            fits(o.right - r.left, line.left - reach.left, line.right - r.right - (o.right - r.left));
    });
}

// Whether an opaque box painted after the lower of two entries, and not the upper one itself, hides
// the place where they cross.
function isHidden(hit, lower, upper, page) {
    return page.boxes.some(function (one) {
        return one.opaque && one !== upper && one.order > lower.order && isInside(hit, one.seen);
    });
}

function checkOverlap(page) {
    function cross(a, b, hit) {
        add(page, 'overlap', locator(a.item, page) + ' | ' + locator(b.item, page),
            crossText(a.seen, b.seen, hit));
    }
    var texts = page.texts.filter(function (one) { return !one.slanted; });
    texts.sort(function (a, b) { return a.seen.left - b.seen.left; });
    for (var i = 0; i < texts.length; i++) {
        var a = texts[i];
        for (var j = i + 1; j < texts.length; j++) {
            var b = texts[j];
            if (b.seen.left >= a.seen.right - OVERLAP_MIN) break;
            var hit = a.layer === b.layer && crossing(a.seen, b.seen);
            if (!hit || isWithin(a.item, b.item) || isWithin(b.item, a.item)) continue;
            if (scrollsClear(a, b, hit, false) || scrollsClear(b, a, hit, false)) continue;
            var lower = a.order < b.order ? a : b;
            if (!isHidden(hit, lower, lower === a ? b : a, page)) cross(a, b, hit);
        }
        page.boxes.forEach(function (paint) {
            if (paintCrosses(a, paint, page)) cross(a, paint, crossing(a.seen, paint.seen));
        });
    }
}

// Whether a painted box cuts across text, or a picture does or hides it. One under text is its ground
// when it holds the whole text, or when the text is already reported for passing its edge. A box over
// the whole text is left to coveredBy.
function paintCrosses(text, paint, page) {
    if ((paint.type !== 'paint' && paint.type !== 'image') || text.layer !== paint.layer) return false;
    var hit = crossing(text.seen, paint.seen);
    if (!hit || isWithin(text.item, paint.item)) return false;
    var above = paint.order > text.order;
    if (isInside(text.seen, paint.seen) && !(above && paint.type === 'image')) return false;
    if (text.faulted && !above) return false;
    if (isWithin(paint.item, text.item) &&
        (isField(text.item) || hit.height < Math.min(text.seen.height, paint.seen.height) / 2)) return false;
    if (scrollsClear(text, paint, hit, above && paint.opaque)) return false;
    return !isHidden(hit, above ? text : paint, above ? paint : text, page);
}

// Opaque boxes painted over text that is not theirs, one entry for each, naming the text it hides
// most of. A box holding nothing that cuts across text is an overlap instead.
function coveredBy(page) {
    var covers = [];
    page.texts.forEach(function (text) {
        var over = page.boxes.filter(function (one) {
            if (!one.opaque || one.order < text.order || one.layer !== text.layer || isWithin(text.item, one.item)) return false;
            if (isWithin(one.item, text.item)) return false;
            var hit = crossing(text.seen, one.seen);
            if (!hit || (one.type === 'paint' && !isInside(text.seen, one.seen))) return false;
            return !scrollsClear(text, one, hit, true);
        });
        over.forEach(function (one) {
            if (over.some(function (other) { return other !== one && isWithin(one.item, other.item); })) return;
            var hit = crossing(text.seen, one.seen);
            var found = covers.filter(function (cover) { return cover.item === one.item; })[0];
            if (!found) covers.push(found = { item: one.item, area: 0, count: 0, detail: '' });
            found.count++;
            if (hit.width * hit.height <= found.area) return;
            found.area = hit.width * hit.height;
            found.detail = 'covers text of ' + locator(text.item, page) + ' by ' + sizeText(hit);
        });
    });
    return covers.map(function (cover) {
        return { locator: locator(cover.item, page), detail: cover.detail + andMore(cover.count) };
    });
}

// ---- Alignment, which is evidence only ----

function strayBlocks(page) {
    var out = [];
    page.families.forEach(function (family) {
        // A background laid under its siblings is not one of the stack.
        var stray = strayBlock(family.blocks.filter(function (one) {
            return !family.blocks.some(function (other) {
                return other !== one && isInside(other.rect, one.rect) && !isInside(one.rect, other.rect);
            });
        }));
        if (!stray) return;
        if (isCentred(stray.one.rect.left - family.parent.left, family.parent.right - stray.one.rect.right)) return;
        out.push({ locator: locator(stray.one.item, page), detail: stray.detail });
    });
    return out;
}

// Numbers at the same place in sibling rows are a column.
function strayNumbers(page) {
    var columns = [];
    page.numbers.forEach(function (one) {
        var path = '';
        for (var row = one.item, depth = 0; row.parent && row !== page.root && depth < 4; row = row.parent, depth++) {
            var column = columns.filter(function (known) { return known.rows === row.parent && known.path === path; })[0];
            if (!column) columns.push(column = { rows: row.parent, path: path, cells: [] });
            column.cells.push(one);
            path = indexIn(row.parent, row) + '/' + path;
        }
    });
    var out = [];
    var told = [];
    columns.forEach(function (column) {
        var stray = strayNumber(column.cells);
        if (!stray || told.indexOf(stray.one.item) >= 0) return;
        told.push(stray.one.item);
        out.push({ locator: locator(stray.one.item, page), detail: stray.detail });
    });
    return out;
}
