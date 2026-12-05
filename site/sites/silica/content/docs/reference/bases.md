---
title: Bases
description: The .base file — views, filters, formulas, and the expression language with its per-receiver function table — plus what writing through a base touches.
---

# Bases

A `.base` file is a saved view over your vault: which notes it shows, grouped and sorted
how, which columns, and computed by what. It opens in the Bases view and embeds in a note
with `![[board.base]]`. The file is YAML you can also edit by hand — Silica reads and
writes the same bytes Obsidian does, unknown keys and file order included.

## The file's anatomy

```yaml
filters:
  and:
    - status == "reading"
    - file.hasTag("book")
formulas:
  ppu: price / pages
summaries:
  spent: sum(price)
properties:
  status:
    displayName: State
views:
  - type: table
    name: Books
    order: [file.name, status, formula.ppu]
    groupBy:
      property: status
      direction: ASC
    sort:
      - property: file.name
        direction: ASC
    limit: 100
```

| Key | What it does |
|---|---|
| `filters` | Which rows the view shows: a statement string, or a mapping with exactly one of `and`, `or`, `not` |
| `formulas` | Name → statement; computed columns read as `formula.<name>` |
| `summaries` | Name → statement; the base's own aggregate values |
| `properties` | Per-property config — `displayName` today |
| `views` | The saved views; each needs a non-empty `name`, and Obsidian refuses the whole file without one |
| `new_item_folder`, `new_item_template` | Where `bases:insert` lands a new note, and what template fills it |

A view's `type` is `table`, `cards`, `list`, `kanban`, `map` or a plugin's own. Silica
registers four layouts — table, cards, list and kanban. A file with any other type still
parses, and the view says `Unknown view type: …` rather than showing nothing.

## The expression language

An expression is a literal (number, string, `true`/`false`/`null`), an identifier, an
array, a regex literal, a parenthesised expression, a unary `-` or `not`, a binary
operator (`+ - * / %`, `< <= > >= == !=`, `&& ||`), a method call, a `.name` property
access, or a `[expr]` array access. `this` is the **base file**, not the row — observed,
and it is why `this.file.name` reads the base's own filename.

Names are case-insensitive: `file.NAME`, `List.Join` and `date.Now()` all resolve.
Values are not. A call the receiver does not have, a property that does not exist, a
 wrong argument count or a wrong argument type each refuse with Obsidian's own string —
`Cannot find function "N" on type T`, `Cannot find "N" on type T`, `Cannot call function
"N", not enough arguments.` / `too many arguments.`, `Type error in "N", parameter "P".
Expected X, given Y.` — and the refusal renders as the cell's content rather than an
error dialog. A failed parse is a node in the tree, not an exception: the statement is
kept and the file is written back intact.

## The function table

Read off Obsidian two ways that agreed: the formula editor's completion list per
receiver, and a brute-force pass over candidate names.

| Receiver | Functions |
|---|---|
| `file` | `asFile`, `asLink`, `backlinks`, `basename`, `ctime`, `embeds`, `ext`, `file`, `folder`, `fullname`, `hasLink`, `hasProperty`, `hasTag`, `inFolder`, `links`, `linksTo`, `mtime`, `name`, `path`, `properties`, `size`, `tags` |
| `list` | `contains`, `containsAll`, `containsAny`, `earliest`, `filter`, `flat`, `isEmpty`, `join`, `keys`, `latest`, `map`, `max`, `mean`, `median`, `min`, `reduce`, `reverse`, `slice`, `sort`, `stddev`, `sum`, `unique`, `values` |
| `number` | `abs`, `ceil`, `floor`, `isEmpty`, `round`, `toFixed` |
| `text` | `contains`, `containsAll`, `containsAny`, `endsWith`, `isEmpty`, `lower`, `repeat`, `replace`, `reverse`, `slice`, `split`, `startsWith`, `title`, `trim` |
| `time` | the date fields (`a`, `d`, `dd`, `ddd`, `dddd`, `day`, `days`, `e`, `g*`, `h`, `hh`, `hour`, `hours`, `k`, `kk`, `m`, `mm`, `millisecond(s)`, `minute(s)`, `month(s)`, `s`, `ss`, `second(s)`, `w`, `ww`, `week(s)`, `x`, `y`, `year(s)`), plus `date`, `format`, `isEmpty`, `relative`, `timestamp` |
| global | `date`, `duration`, `escapeHTML`, `file`, `html`, `icon`, `if`, `image`, `link`, `list`, `max`, `min`, `now`, `number`, `random`, `today` |

It is **not** the JavaScript prototype: `12.345.toFixed(2)` works although `Number`'s
prototype carries only `renderTo`, and `[3,1,2].length()` is refused although `List`'s
prototype has `length`. Null answers every call with null, and three names differ —
`isEmpty()` is true, `isTruthy()` is false, `toString()` is the string `"null"`.

## Editing through a base

A cell you type into is a write to the **note's frontmatter**, not the base: the same
planner the property editor uses, over that note's own bytes, so its line endings, its BOM
and every key the edit did not touch keep their bytes. Only one of the three column
sources can be edited — a frontmatter property can; a `file.*` property is the
filesystem's and a `formula.*` is computed, so both refuse.

Three writes land in the **base** instead, through the header menu: **Hide column**
removes the property from `order`; **Summarize…** writes `summaries`; **Sort A → Z** /
**Sort Z → A** prepend `{property, direction}` to the view's `sort` list, with **Clear
sort** removing it; and dragging a header writes `columnSize` as a pixel map keyed by the
id in `order`, with 88 px the floor. The toolbar carries the sort and group comboboxes,
the filter row (property, operator, value), the limit, and **Add property**.

## When a file does not parse

The view shows Obsidian's own banner — `Unable to parse your base file:` — above the
message, and in every one of these cases the file's bytes and its mtime are left alone:

- the document is not a mapping, or `views` is present but not a list;
- a view is not a mapping, or has a missing or empty `name` — numbered from one, as
  Obsidian counts;
- a filter mapping carries something other than exactly one of `and`, `or` and `not` —
  the one place unknown keys are not tolerated.

## The commands

`bases:new-file` creates a base beside the current folder, `bases:add-view` and
`bases:change-view` manage the view list, `bases:add-item` and `bases:insert` create a
note from the base's `newItemFolder` and template, and `bases:copy-table` copies the
table to the clipboard as it stands.

## What the format carries that Silica does not draw

The `map` view type parses and is preserved on write; there is no registered layout for
it, so such a view shows its unknown-type banner. Beyond that, the format's own details —
the file kinds, the property encodings, the write ordering rules for unknown keys — are
under [vault files and formats](/docs/reference/formats/).
