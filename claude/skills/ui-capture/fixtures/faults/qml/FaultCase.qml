import QtQuick
import QtTest
import "../../../scripts/geometry-walker.js" as Walker

// Compares what the walker reports of one item with the lists a test names. An entry of a list is
// the kind, or the capture.json key, then the locator; what is not named must not be reported.
TestCase {
    when: windowShown

    function check(item, geometry, evidence) {
        const found = Walker.walk(item);
        compare(found.geometry.map(one => one.kind + " " + one.locator).sort(), (geometry || []).sort(),
                JSON.stringify(found.geometry));
        const lists = [];
        for (const key of ["covered", "alignment", "truncated"]) {
            for (const one of found.report[key] || []) lists.push(key + " " + one.locator);
        }
        compare(lists.sort(), (evidence || []).sort(), JSON.stringify(found.report));
        compare(found.report.size, [item.width, item.height]);
        verify(/^qml-\d+$/.test(found.report.probe));
        return found;
    }
}
