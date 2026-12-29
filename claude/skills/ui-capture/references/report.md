# The capture report

What a capture run writes under its `--out` directory. The web probe, the QML walker and a terminal capture command write the same shapes, so `tomlctl capture check` reads every stack alike; [`capture`](../../tomlctl/references/capture.md) says what the check makes of each key.

## Files

- `<state>.png` or `<state>.txt`, one or both per state.
- `geometry.json`: state name to an array of `{kind, locator, detail}`, `kind` one of `overflow`, `clipping`, `overlap` or `offscreen`. No other kind and no other key is added, since a review reports each entry as a defect.
- `capture.json`: state name to one object holding everything else that was measured. It is optional.

[The command](../SKILL.md#the-command) says how a sized or themed capture is named.

## capture.json

```json
{
  "library-02": {
    "size": [1280, 800],
    "content": [1280, 1432],
    "must_fit": false,
    "theme": "light",
    "errors": ["TypeError: rows is undefined"],
    "covered": [{"locator": "button.help", "detail": "covers text of td.price by 24x24"}],
    "alignment": [{"locator": "ul > li:nth-child(3)", "detail": "left edge 7 px off its 4 peers"}],
    "truncated": [{"locator": "td.title", "detail": "shortened with an ellipsis"}],
    "probe": "web-<n>"
  }
}
```

| Key | Holds |
|---|---|
| `size` | The width and height of the window the state was declared at, in pixels, or columns and rows for a grid |
| `content` | The width and height the content wanted, the tallest inner scroller included |
| `must_fit` | Whether the state is meant to fit its window without scrolling; absent reads as `false` |
| `theme` | The theme it was captured in; absent where the project has one theme |
| `errors` | Every error logged while the state was reached; the capture command collects them |
| `covered` | A box painted over words or a control that are not its own, and carrying no overlay mark: a fixed or absolute one, or a coloured one in the flow |
| `alignment` | One block off the left edge its three or more stacked peers share, or a number off its column |
| `truncated` | Text the stack shortened itself, with an ellipsis |
| `probe` | The script that measured and its version, `web-<n>` or `qml-<n>`, so a stale copy in a project shows; a grid has none |

Every key but `size`, and `probe` on an image state, may be left out when there is nothing to say.

## Overlay mark

A deliberate overlay, such as an open menu or a floating button, carries `data-capture-overlay` on the web and a truthy `captureOverlay` property in QML. A marked item, and everything in it, is left out of overlap and `covered`. A QML `Popup` is no item, so mark its `background` and its `contentItem`. A text grid has no mark.
