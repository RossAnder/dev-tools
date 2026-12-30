# Showing a choice as specimens

A specimen is a small real piece of the project's interface, drawn so that the user can choose by looking. [specimens.html](../assets/specimens.html) shows specimens in pairs: one pair at a time, side by side, under a question. The user presses 1, 2, or 0 for neither, and may add a note. The last screen is one line for them to paste into the chat.

## Contents

- [A fair pair](#a-fair-pair)
- [The question](#the-question)
- [Filling the page](#filling-the-page)
- [A QML or terminal project](#a-qml-or-terminal-project)
- [Look before the user does](#look-before-the-user-does)
- [Reading the answers](#reading-the-answers)

## A fair pair

- **One difference.** Two specimens that differ in colour and in spacing tell you nothing about either. When two things have to change together, such as a text size and its row height, say so in the specimens' names.
- **A difference you can see.** 14 px against 15 px is a question for nobody. Go far enough each way that the user has a feeling about it.
- **Two real candidates.** Draw both as well as you can. A weak one put there to lose wastes the question.
- **Real words and data.** Take them from the project: its longest name, its usual number of rows, its actual labels. Round numbers and "Item 1" make every design look tidy.
- **Real parts and tokens.** Copy the markup and styles of the shared part and the token values from their source. Change only what the pair is about.
- **The same size and place.** What does not differ stands at the same spot in both, so that the eye goes to what does. The page gives both the same width and height; the rest is up to the specimen.
- **Never a generic template.** If a specimen could belong to any app, it asks about taste in general. The two example pairs in the page are of an invented tide app. Replace them, their colours included.
- **No favourite.** Do not mark one as recommended, and do not always put yours in the same place.

Ask only what the code and the user's references have not already answered. Later pairs start from what earlier ones settled, so a few pages of two or three pairs work better than one long one.

## The question

Say what the reader of the screen is doing, then ask which one serves it, in words that need no knowledge of design.

- Good: "You are looking for the lowest water of the week. Which one is easier to read down?"
- Not: "Do you prefer compact or comfortable density?" That asks about words. The user can answer it without looking.

When the choice is about character and not about a task, ask that plainly: "Which one feels more like this app?" Do not name the difference in the question if seeing it is the point.

## Filling the page

Copy the page to the session's scratchpad directory, with any pictures beside it. A filled page is never committed or published. Replace what stands between the comment at the top and "End of the pairs", and leave the rest alone.

```html
<template id="shared">
<style>:root { --ink: #22303a; } /* token values, and styles both specimens need */</style>
</template>

<template data-pair="row height">
<h2>The question?</h2>
<div data-specimen="close rows"> ... </div>
<div data-specimen="open rows"> ... </div>
</template>
```

- `data-pair` and `data-specimen` are short names in plain words. They come back in the answer line, and the user does not see them before that.
- Each specimen is drawn in a document of its own, made of `shared` and then the specimen. The project's `:root`, `body` and class names work as they are, and nothing leaks into the other one. Put the difference in a `<style>` inside the specimen.
- The page adds nothing but a white background, no body margin, `border-box` sizing and a plain font for `<pre>`.
- A specimen gets a bit under half the window's width, so width rules in the project's styles answer to that. When one is too wide, the page puts the pair one below the other. Both frames take the height of the taller specimen. For one that fills its window, such as a layout using `100vh`, give the pair a `data-height` in pixels.
- Nothing is fetched from the network: no font service, no script, no remote picture. Paste a font in as a `data:` address. The user's browser may be on another machine, without the fonts installed here, and a browser may refuse a font file to a page opened from disk, as the check below opens it.
- A specimen that is a picture holds one `<img>` and nothing else, with a path beside the page. It is shrunk to fit its side, and a click shows it at full size. Use pictures for a whole screen, and take both at the same window size.

## A QML or terminal project

Do not imitate its parts in HTML. The imitation has other fonts, other spacing and other edges, and the user would be choosing something they will never get. Show what the project itself draws:

- **QML**: change the token or the part, capture it, change it the other way, capture it again, and put the original back. The two pictures are the pair. The `ui-capture` skill says how a project captures.
- **Terminal**: paste the two captured text grids, each in a `<pre>`, with `&`, `<` and `>` escaped. When the choice is about colour, use two pictures of the terminal, because a text grid carries none.

Do the capturing in a copy of the part, or in a small file made for the purpose, whenever the project allows it. A session leaves no screen of the project changed.

## Look before the user does

Render the page and read the picture:

```bash
bash <ui-capture-skill>/scripts/render.sh <page.html> <out-dir> page
```

`geometry.json` covers the page around the specimens and not what is inside their frames, so look for cut or overlapping text yourself. `capture.json` lists a picture that could not be loaded, and a pair without its question or its two specimens. Only the first pair is drawn. To see another, move it to the top of a copy.

Then put the page, with any pictures it loads, in a folder of its own, serve that by the `dialogue` skill, section "Pages", and ask the user to paste the line the page ends with.

## Reading the answers

```text
Specimens | next tide: 2 (next tide marked by size), note "the size does it, not the colour" | row height: neither
```

- **A number** is the choice, with the specimen's name after it.
- **`neither`** says that both are wrong. Ask what is missing, in plain chat, before drawing another pair.
- **`skipped`** is no answer. Leave the question open and do not choose for the user.
- **A note** often says more than the number. When the two disagree, ask.

A choice holds for what the pair showed. Write it into the design as a token, a rule or a sentence of character, and keep the user's words where they gave some.
