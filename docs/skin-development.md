# Developing a skin

[skins.md](skins.md) is the contract: what a skin may write and which hooks the core keeps for it. This document is
the working guide that goes with it. It sums up what building the three built-in skins after other forums ran into,
why, and what was done about it, and ends with a checklist for the next skin.

## How the built-in skins were built

Each built-in skin takes after another forum's default look: `atrium` after NodeBB's Harmony, `harbor` after Flarum,
`ledger` after Discourse's Foundation theme. Each was built in rounds: compare a page of the reference forum with the
same page under the skin, pick the differences worth closing, close them, and write down what stays different ("What
… leaves out of …" in [skins.md](skins.md), "Built-in skins"). A round ended in three commits:

1. **Core**: what the skin needed from the templates and the frame: optional elements, hooks, frame options, places,
   data the pages did not have yet, with their tests and documentation.
2. **Modules**: new behavior modules, or changes to existing ones.
3. **The skin**: `skin.toml`, `skin.css`, the skin's own tests and its row in "Built-in skins".

Atrium took three rounds, Harbor two, Ledger five. Together they added 14 frame options, 32 behavior modules (Ledger
turns on 24 of them) and about 45 kinds of optional elements. Most of the work went into the first two commits of each
round: a skin can only show what the core writes, so nearly every visual idea started as a core change.

Afterwards, what two or more of the three had chosen alike became the core's own default ([skins.md](skins.md), "What
the built-in skins share"): the `default` skin's frame, layout and modules, thirteen of the optional elements (now
ordinary parts of list rows and thread pages), the flat surfaces, small corners and the colors they shared. Each
skin's stylesheet and palettes lost what the core now writes (about 340 declarations and 276 palette values in all)
and gained rules for what it does otherwise (about 180 declarations), such as hiding an element the other two show.

The move left two kinds of leftovers that a comparison of pages cannot see, since they change nothing: resets of a
look the core no longer draws (`border: 0` and `background: none` on the list pane, the thread and its replies, which
had been cards), and copies of core rules under another selector. `scripts/skin-lint.mjs` finds both ("What a skin
no longer needs" below).

Moving a declaration into the core is not always safe, because whatever the skin still writes beats every core rule
([skins.md](skins.md), "Cascade layers"): a core rule for a state (`:hover`, `:focus-within`, `[aria-current]`,
`.is-unread`) loses to a skin's base rule for the same property, and so does a core rule for a variant
(`.button--small` under a skin's `.button`) or for a narrow screen. Harbor's search field lost its focus border that
way until its own `:focus-within` rule came back, and Ledger relied on the core's unread dot for rows whose count is
not known. A comparison of pages at rest shows neither; the browser checks (`npm run test:checks`) show the first,
and only reading the skin's rules for a hook shows the second.

## Problems and what was done

### The checker refuses rules a skin needs

`gono-forum-cli skin check <dir> --builtin` (`css_check.rs`) holds built-in skins to the style guide. Among what it
refuses ([skins.md](skins.md), "Two kinds of rules"):

- media queries other than `max-width` at 900, 760, 700, 640, 480 and 420 px: no `min-width` at all, and nothing at the
  side column's own width (it folds at 1099px);
- radii other than the design variables', `font-weight: 700`, borders other than 0, 1 and 2 px;
- `content` other than empty, so no symbols or words from CSS;
- `outline: none` on focus rules;
- any selector naming `colophon`;
- sizes (padding, margin, widths, gaps, font size) on anything under `masthead*`, since `router/nav_fit.rs` measured
  the header.

**Why.** These keep built-in skins inside the style guide, accessible, and the header within the widths the server
fitted the navigation to. Most are right; a few (the missing wide breakpoint, header items a skin adds) stop rules
that would be harmless.

**What was done.** Each such rule moved into the core behind a frame option or an attribute on `<html>`, so the core,
which the checker does not read, writes it:

- `frame.side_foot` puts the side column's foot at the bottom of the window from 1100px up, in `frame.css`;
- `frame.colophon_column` moves the footer into the main column, since no skin may name `colophon`;
- `a.masthead__back--thread` is sized by the core and only shown by a skin, because sizes on masthead children are
  refused;
- icons a skin wanted to draw with `content` became optional `<svg>` elements in the templates (the pin and lock, the
  edited pencil, the Reply and Quote icons).

**Since then.** The checker takes `min-width` one pixel above each breakpoint (901, 761, 701, 641, 481, 421 px) and
the side navigation's own width (`min-width: 1100px`, `max-width: 1099px`), so the side column's wide layout and
wide-only rules no longer need the core ([styles.md](styles.md), "Breakpoints").

**Next time.** Run the checker after every few rules, not at the end. When it refuses something, decide early whether
the rule belongs in the core (a frame option or an optional element), rather than bending the skin around it.

### A skin's rule beats the core's at every width

The cascade layers are `guards, core, skin, member` ([skins.md](skins.md), "Cascade layers"): any normal declaration in
`skin.css` beats any in the core, whatever the selectors' specificity. So a skin rule written without a media query
also wins over the core's narrow-screen rules for the same property:

- Ledger's `.floor > .row-body { display: grid }` beat the core's phone rule `display: contents`, which lets the
  avatar stand beside the floor's head on phones; the avatar ended up in the middle of the post.
- Ledger's `.side-nav { display: flex }` beat the core's `display: none` from 1099px down, which showed the side
  column on phones.

**Why.** The layer order is what lets skins override the core without specificity fights, and the checker allows
only `max-width` queries, so a skin cannot say "from 641px up" and leave narrower screens to the core.

**What was done.** The skin repeats the core's narrow rule in its own `@media (max-width: …)` block (Ledger's phone
floors), or the rule moved into the core behind a frame option (the side column's foot).

**Since then.** A skin can keep such a rule to wide screens with `@media (min-width: 641px)` (or 761, 901, 1100 px)
and leave the narrow ones to the core ([skins.md](skins.md), "Cascade layers").

**Next time.** Write every `display`, `grid-template-*`, `position` or `order` a skin sets on a frame, row or floor
element inside a `min-width` query, or check it at 900, 760 and 640px; the browser checks on phone widths catch
overflow but not a layout that is merely wrong.

**Within one skin** specificity still decides between its own wide and narrow rules: Ledger's
`.floor:not(.floor--sub) { grid-template-columns: 48px minmax(0, 1fr); column-gap: 14px }` (0,2,0, no query) beat its
phone rule `.floor { grid-template-columns: 40px minmax(0, 1fr) auto auto }` (0,1,0), so phones kept the wide grid:
the name, the edited mark and the time fell into implicit columns, and the post, which spans the explicit ones, stopped
short of the floor's end. The wide rule now stands in `@media (min-width: 641px)`; the same query keeps a wide rule out
of the skin's own narrow ones.

**States, too.** The layers make a skin's rule for an element in every state beat the core's rules for a state of
it. Harbor and Ledger wrote `color`, `background` and `border-color` on every `.actions-bar .icon-button` and
`.floor__action`, which took the core's pressed colors (a bookmarked post's favorite color, a liked post's like) and a
tipped post's ground away: under both a pressed control kept only its filled icon, and Ledger's palettes named a red
for a liked heart that never showed. The skins now leave the states out of their rules
(`:not([aria-pressed="true"], [data-active="true"], [data-tipped])`, also in Ledger's post menu) and let the core
draw them ([skins.md](skins.md), "Thread pages"). A state the server writes is listed with its element in
[skins.md](skins.md); a comparison at rest does not see one, so check a restyled control pressed, tipped, hovered and
focused.

### Module styles lose to skins

A behavior module's styles live in the core's `behaviors.css`, so a skin's rule on the same element wins. Ledger's
side sections folded with `display: none` stayed open under a skin rule that set `display: grid` on the tree, and the
phone timeline's bottom sheet kept the aside's look.

**What was done.** A module that hides something sets the `hidden` attribute (the `guards` layer keeps it hidden
whatever a skin says); a module that restyles a block moves it into an element of its own that no skin styles
(`floor-position` moves the outline block into `div.floor-position__sheet`). [skins.md](skins.md) ("Behavior modules",
"Markup") now says so.

### Hiding what the page could have said

The core hid a few things with selectors that worked out from the page what the server already knew: the board badge
in the rows of a board's own page (`.site-main:has(.board-head[data-board]) … :not(:has(.row-meta__board)) >
.row-end`), the pinned rows after the first on phones (`.rows__item--pinned ~ .rows__item--pinned`), the pager under
the replies and the list of providers on the account security page while they were empty. Any skin rule that set
`display` on such an element undid the core's (see "A skin's rule beats the core's at every width"), so each skin
copied the rule, and the copies differed: Atrium's hid the badge but not its `row-end`, Atrium's and Ledger's looked
for the board head inside `.listing`, Harbor's repeated the core's word for word and again in a phone grid rule, and
Ledger repeated the pinned rule because its rows are grids.

**What was done.** The page writes what it knows: `hidden` on the `span.row-end` of the rows of the page's own board,
`rows__item--pinned-extra` on the pinned rows phones leave out ([skins.md](skins.md), "List rows"), and no pager or
provider list where they would be empty. `hidden` is in the `guards` layer, so the copies went. The pinned rows stay
a `core` rule, since only phones leave them out and a look may show every pin. Ledger keeps one line naming the class,
and Harbor, whose phone rows are grids too and so had shown every pin on phones, gained the same line.

**Next time.** Before hiding something with `:has()` or a sibling selector, ask whether the server knows the state.
If no look should show the element, write `hidden` or leave it out; if a look may, give the state a class or an
attribute and hide by that. A `:has()` that only decides how something is drawn, or that a look is meant to undo
(Ledger shows the board tree's directory link, which the core hides beside a nav-site block), stays CSS.

### Skins cannot add markup

Templates are compiled into the binary and skins bring no HTML. Every element a reference forum shows and the core
did not write (an icon before a title, a back button, a welcome over a search box, a list's end, a "read on" line,
counts in a board head) had to become an optional element: written by the core, hidden in the default look by
`[data-optional] { display: none }`, shown by a skin with `display`. Each one costs a template change, translations
in both languages where it has words, a row in [skins.md](skins.md) ("Optional elements") saying what it stands in for,
a case in `tests/skin_hooks_http.rs`, and sometimes a query (posters, excerpts, counts), with its entry in
[queries.md](queries.md) and a cache key bump.

**Why.** It keeps the page complete without the skin and keeps skins safe to import, at the price of one core change
per visual idea.

**Since then.** `tests/skin_docs.rs` compares the templates with [skins.md](skins.md): an element written with
`data-optional` that the "Optional elements" section does not name, or one it names that no template writes, fails
the test, with neither a database nor Redis. The section is one heading per element, so it reads as an index.

**Next time.** Look for an existing element first: the "Optional elements" section names about 30, and "List rows"
and "Thread pages" what every skin already shows. Where the new
element stands in for something the page already says, the skin must hide that, or screen readers read it twice.

### Text for screen readers only, copied by hand

A skin that turns a label into an icon or drops a heading its layout does not need must keep the words for screen
readers, and since it cannot add the `sr-only` class to the markup, it copies the class's declarations. By the end the
three skins had fourteen such rules (Atrium 3, Harbor 2, Ledger 9) and the core ten beside `.sr-only` itself, each
written out again, and they differed: most lacked `padding: 0`, some added `margin`, `border: 0` or offsets, one relied
on another rule for `overflow` and `white-space`. Two were not needed at all: Ledger hid the timeline's heading in the
aside, which the core already hides, and Harbor showed the rows' author name (which the core hides) and then hid it
again in rows with a reply, where showing it only in rows without one says the same.

**What was done.** Each stylesheet now writes one such rule for each media query, its selector a list of everything it
keeps for screen readers, with exactly the declarations of `.sr-only` ([skins.md](skins.md), "Text for screen readers
only"); a rule that does something else to the element as well (Atrium's last replier keeps its offsets) is the only
one in its query. The two redundant rules went. The core's skip link and notifications link keep rules of their own,
since they show again on focus. A manifest key from which the server would write the rule was considered and left
out: every such element was one look's choice or depended on a width or a state, so it would have moved fourteen CSS
rules into a new part of the contract without making any of them unnecessary; nor could the templates write `sr-only`
on any of them, for the same reason.

**Next time.** To keep something for screen readers, add its selector to the skin's rule for that media query, or start
one there. `node scripts/skin-lint.mjs --strict` fails on a second rule in the same query and on one that lacks a
declaration.

### Behavior modules live in the core

Skins bring no scripts; modules are core files turned on by name. Each new module needs `static/js/behaviors/<name>.js`,
its entry in `BEHAVIORS` (`skins/manifest.rs`), its strings in `locales/{en,zh-CN}/js.ftl`, its styles in
`behaviors.css`, a row in "Behavior modules", and the skin's tests list of modules (`tests/skin_ledger_http.rs` keeps
Ledger's 24 in order). `gono-forum-cli` shares `BEHAVIORS`, so it refuses a manifest naming a new module until it is
rebuilt too (`cargo build -p gono-forum-web --bins` builds both).

Pitfalls met while writing them:

- **Order.** A page loads the modules in the order of the skin's `[behaviors] enabled`, and their `gonof:ready`
  listeners run in that order. `post-menu` moves controls into the menu `post-tools-menu` folds, so Ledger lists
  `post-tools-menu` first.
- **Boosted links.** htmx handles clicks on boosted links itself; a module that turns a link into something else
  (`user-card` on a member's name) listens in the capture phase and stops the event.
- **Swaps.** `gonof:swap` passes htmx's `detail.target`. For an `outerHTML` swap that is the element that was replaced,
  no longer in the page, so modules that need the new nodes look at the whole document again.
- **Out of band swaps.** A reply posted in place brings parts of the page out of band (the thread summary, the header's
  notification link); a node a module had moved or enhanced is replaced by a fresh copy, which the module must handle
  again on the next `gonof:swap`.
- **Options.** Modules had no settings in `skin.toml`. `docked-composer` read a custom property the skin set on the
  box (`--composer-preview: beside`) with `getComputedStyle`, which has the advantage of following media queries.

**Since then.** Modules register with `window.gonofModule(name, { start, after })` in `site.js`, which checks whether
the page loads them, starts them in order (`after` names the modules one must follow), calls them again after a swap
with each element the swap brought into the page (`detail.scope` of `gonof:swap` says the same to other scripts) and
hands them their options. Skins give options in `[behaviors.options.<module>]`, checked against
`skins::manifest::BEHAVIOR_OPTIONS`; Ledger's preview beside the field is `preview = "wide"`
([skins.md](skins.md), "Behavior modules").

### Hard-coded asides

The member center, ranks, friend links, verified members, member search, a member's space and the editor write their
asides in their templates instead of taking them from layout places, so a skin's `[layout]` cannot empty them. Ledger
hid them with `:has()` selectors on `layout--stack` and turned the member center's card into a head.

**Since then.** The asides of the member lists (`site.aside`: ranks, friend links, verified members, member search) and
of the member center (`member.aside`, after the member's own card) are places, with the old content as their core
default, and Ledger empties both. A member's space (its tabs) and the editor (its help) keep theirs.

### Three defaults

Once the `default` skin took what the built-in skins share, "the default" meant three things: what a manifest that
leaves out a frame key gets (`Frame::default()`: the top navigation with the header's boards, avatars left to members),
what a place no layout sets shows (`layout::core_default()`: the asides as before layouts, an empty side column, the
member card in the thread page's aside), and what the `default` skin's manifest chooses (side navigation, round
avatars, the Reply button over the timeline, ten modules). An external skin that wrote only its palettes got the first
two, not the look a site starts with, and nothing said so.

**Since then.** The first two stay the core's, so skins written before keep their look, and `base = "default"` makes a
manifest take what it leaves out from the `default` skin instead ([skins.md](skins.md), "What a manifest leaves out").
`skin check` lists what a manifest leaves out of what the `default` skin writes and what the skin gets there, with or
without `base`. A change to the `default` skin's `[frame]`, `[layout]` or `[behaviors]` now reaches every skin based on
it, so it needs the same care as a change to the core default.

**Which `default` skin.** A source build whose `apps/web/skins/default/` failed its checks used to swap the `default`
skin for a stand-in, the core frame, for the rest of the process, while a skin with `base` still read that failing
`skin.toml` whenever it parsed: it inherited choices the `default` skin itself no longer showed. Now the `default`
skin in effect is the first that passes of the source tree's copy, the copy compiled in and the stand-in (version
`0.0.0-stand-in`), each step logged with why, and a skin with `base` inherits that one: the last build's choices while
the source tree's file is broken, and the core's under the stand-in, which writes nothing ([skins.md](skins.md),
"Sources", "The `default` skin in effect"). The unit tests check the compiled copies as well as the source tree.

### Board variables reach only `[data-board]`

`--board-color`, `--board-on-color` and `--board-glyph` are set on elements carrying `data-board`. A copy of the board
badge in the header (`header-title`) and the rows of a member's activity had none, so the core had to add `data-board`
where a skin wanted a board's color.

### Figures in the mono font

The core sets counts, ranks, levels, floor numbers and page links in `--font-mono` in a dozen rules across
`components.css`, `thread.css` and `site.css`. A skin that wants them in the body font lists every selector (Ledger's
rule named 11 and missed the days of the sign-in calendar), and misses the ones added later.

**Since then.** Those rules read `--font-figures` (`var(--font-mono)` by default) with `tabular-nums`, and a skin sets
`:root { --font-figures: var(--font-sans); }` alone, as Ledger does ([styles.md](styles.md), "Design variables").

### Sizes worked out by hand

Atrium's wide topic rows placed the stat boxes, the last-activity column and the last replier's avatar absolutely, at
offsets worked out by hand: the row's `padding-inline-end: 528px` was 240 + 16 + 3 × 84 + 2 × 4 + 12, and the boxes
stood at 432, 344 and 256px from the end. Ledger wrote its four column widths in six grid templates, and rewrote the
templates whole where the views column folds away. Changing one size meant finding every number made from it.

**Since then.** Each such size is a variable of the skin's own, declared once on the element it sizes (the row, the
floor, the board head), and every offset made from it is a `calc()` over those variables; a narrower layout changes the
variable, not the rules. Ledger's narrower lists set the views track to 0 (`--ledger-views-w: 0px`), which takes no
room because the rows have no column gap.

Atrium's wide rows took a template change first. Their labels line was one flow of items from three wrappers
(`row-headline`, `row-meta`, `row-end`), and a grid cell holds one item. The board badge could not simply move next to
the labels: the default look and Harbor keep it at the row's end, outside the row body, and a badge inside the
headline's box cannot get there. So the headline now ends with an optional `span.row-tagline` holding a copy of the
badge and the started time, moved there from the meta line ([skins.md](skins.md), "Optional elements"); Atrium shows it
and hides `row-end`. Above 900px the headline is then the grid's text cell, and the stat boxes and the column of the
last activity are tracks written once in `grid-template-columns`; the grid's rows are the column's two lines, each half
a box tall, so the column needs no offsets either.

**Next time.** Prefer a grid whose tracks are the sizes, where the items are the row's children (or are given to it
with `display: contents`); where the layout needs offsets, name the sizes:

- `--<skin id>-<part>-<what>` (`--atrium-row-pad`, `--ledger-posters-w`). The checker refuses only `--gonof-*` and
  holds the design variables of [styles.md](styles.md) to their values; the prefix keeps a skin's own variables apart
  from the palette tokens, the core's variables and the board variables.
- On the element whose layout they belong to, not `:root`: custom properties inherit, so the descendants placed from
  them see them, and a rule for one view does not reach others.
- A value the core sets (the row avatar's 40px) is written as such, `calc(40px + 16px)` beside a comment, so the
  relation shows.
- Before moving an element in a template so that one skin can group it, look at where every look places it: an
  element another look keeps in another box (the default look's badge at the row's end) is copied into an optional
  wrapper instead, and the skin that shows the copy hides the original.
- Read a least height against `box-sizing`: every element is `border-box`, so `min-block-size` counts the padding,
  and Atrium's `min-block-size: 56px` on rows with 48px of block padding never held one open. Its boxes reach 2px into
  the padding of a row whose headline is 54px tall, and the grid keeps that by setting them in rows that do not grow.

### Tests and caches that need care

- `tests/default_layout_http.rs` compares the default layout's HTML byte for byte with recordings in
  `tests/default_layout/`, so a template change must keep its whitespace (partials end without a newline), or record
  again with `GONOF_WRITE_DEFAULT_LAYOUT=1` and review the difference.
- Changing how post bodies render (the quote heads, say) needs the tag version of
  `cache::registry::RENDERED_BODIES` bumped, or cached bodies keep the old markup.
- `cache::redis::tests::tls_connections_start_a_handshake_instead_of_panicking` sometimes failed with "early eof" in a
  busy full run and passed alone: the client's two-second timeout ran out after it had connected and before it sent
  its ClientHello. The test now gives it a minute; the closed connection ends it long before.

### What a skin no longer needs

The checker says what a skin may not write; nothing said what it need not write. After the default look took what the
skins shared, each of the three still carried about twenty declarations that reset a card the core had stopped
drawing, Ledger a copy of the core's rules for the side column's links and a rule written twice with other values,
and several comments described rules that had moved away. A comparison of computed styles passes all of these: they
change nothing, which is why they stayed.

**Since then.** `node scripts/skin-lint.mjs` reads the built-in skins' stylesheets beside the core's and the
templates, and lists:

- `dead`: a reset (no border, ground, shadow or corners, overflow shown) on an element where neither the core nor the
  skin draws one;
- `same`: a declaration the core makes with the same selector, media query and value, where no other rule of the
  skin or the core sets that property on the element;
- `twice`: one selector setting a property again in the same media query;
- `sr-only`: a rule that hides the way `.sr-only` does and lacks one of its declarations, or a second such rule in
  the same media query;
- with `--all` also `restated` (a copy of a core declaration beside other rules for the property: usually needed, see
  "A skin's rule beats the core's at every width") and `shared` (a declaration two or more skins make alike, a
  candidate for the default look).

It reads which classes, tags and attributes meet on an element from the templates, so it knows nothing of elements a
script builds or of states a script sets; it is a list to read, and a removal is checked in the browser like any
other change. `scripts/verify-skins.sh` runs it with `--strict`, which fails on the first four kinds.

**Next time.** Variants of a palette are written over the skin's main palette (`"extends": "main"`,
[skins.md](skins.md), "Palettes") and list only what they change, so a color the variants share is changed in one
file.

### Checking a round costs an hour or more

A round was checked with the Rust suite on SQLite (about 10 minutes) and on MySQL 8.4 (about 15, on throwaway servers),
`skin check --builtin` for each skin, the browser checks once per skin (`GONOF_E2E_SKIN=<id> npm run test:checks`: 184
checks each, for the default look and three skins) and the other browser specs, and the work was split into its three
commits by script, each built and tested again.

**Since then.** `scripts/verify-skins.sh` runs all of it in one command, starting a throwaway Redis (and with
`--mysql` a throwaway MySQL) itself, with each step's log in `.local/verify/<time>/` and a summary at the end;
`--quick` runs the builds, the checker, the skin and layout tests and the skin browser specs only ("Checking a
change" below).

### Seeing a change

- `skin.css` and `skin.toml` of a built-in skin were compiled in (`build.rs`), so every change needed a rebuild and a
  restart of the development server; core styles (`npm run build:styles`) and module scripts are read from disk in a
  source build and need neither.
- A preview (`/manage/skins`, "Preview") shows a skin to the administrator who started it. There was no way to see it
  as a visitor without making it the site's skin.

**Since then.** A source build reads the built-in skins from `apps/web/skins/` when it starts and on "Rescan", so a
change to a built-in skin shows after "Rescan" at `/manage/skins` (or a restart), without building
([skins.md](skins.md), "Sources"). **Visitor link** at `/manage/skins` makes an eight-hour link that shows a skin to
whoever opens it signed out ([skins.md](skins.md), "Preview").

### `docs/skins.md` is hard to edit

The "Built-in skins" rows, several behavior module rows and the thread summary's optional element were single table
rows thousands of characters long, which are hard to read, review and change.

**Since then.** Each built-in skin, behavior module and optional element has a heading of its own, wrapped at 120
columns like the rest of the file; the words are the same.

## Seeing a change while working

In a source build (`cargo build -p gono-forum-web --bins`, the development server of `.claude/launch.json` or any
`target/debug/gono-forum-web`):

| Changed | To see it |
| --- | --- |
| A built-in skin's `skin.css`, `skin.toml` or palettes | "Rescan" at `/manage/skins` (or restart); no build |
| Core styles under `frontend/styles/` | `npm run build:styles`, then a reload that bypasses the browser's cache (the address keeps its `?v=` until a restart) |
| A module script under `static/js/behaviors/` | a reload that bypasses the browser's cache |
| Templates, Rust, translations, the list of modules | `cargo build -p gono-forum-web --bins` and a restart |

To see a skin as visitors do, use **Visitor link** at `/manage/skins` and open the address in a private window.

## Checking a change

```bash
scripts/verify-skins.sh --quick     # builds, checker, lint, skin and layout tests, skin browser specs
scripts/verify-skins.sh             # Rust suite on SQLite, browser checks for all four looks, other specs
scripts/verify-skins.sh --mysql     # the same, and the Rust suite on a throwaway MySQL 8.4 too
```

It starts a throwaway Redis unless `GONOF_TEST_REDIS_URL` is set, uses `GONOF_TEST_MYSQL_URL` when it is set, writes
each step's log to `.local/verify/<time>/` with a `summary.txt`, and goes on after a failed step. `--skins "ledger"`
narrows the browser checks to some looks, `--no-browser` leaves them out.

## Checklist for a new skin

Before:

- [ ] Name the reference forum and theme, and keep its pages open beside the development site.
- [ ] Read [skins.md](skins.md) from "Frame" to "Optional elements", "What the built-in skins share" and the "What …
      leaves out" lists of the other skins: much of what the reference shows already has a hook, and what the skins
      share is already the default look, so a skin writes only what it does otherwise.
- [ ] Copy the closest built-in skin's `skin.toml` as a start: frame options, `[layout]` places (the asides of the
      member lists and the member center included), modules and their options. Built-in skins write all three out;
      an external skin that starts from the default look can write `base = "default"` instead and only what it does
      otherwise ([skins.md](skins.md), "What a manifest leaves out"). `skin check` lists what the manifest leaves out
      and what the skin gets there. Write each variant palette over the main one (`"extends"`), with only what it
      changes.
- [ ] Add `skin-builtin-<id>-name` and `-description` to `locales/{en,zh-CN}/skin.ftl`, and build once so the new id is
      compiled in; from then on "Rescan" shows changes to its files.

Each round:

- [ ] Compare page by page (lists, a board, a thread in both views, a member's space, the member center, search, the
      forum directory, sign-in, an error page) at 1440px and 390px, light and dark, signed in and as a visitor
      (**Visitor link**).
- [ ] For each difference, in this order: palette token or design variable (`--font-figures`), `skin.css`, an existing
      optional element, frame option or place, an existing module or one of its options; only then a core change.
      Where the reference leaves out something the default look shows (a row's poster avatars, a post's action
      icons), hide it in `skin.css`.
- [ ] Core changes: the template, both locales, [skins.md](skins.md), `tests/skin_hooks_http.rs` (optional elements;
      `tests/skin_docs.rs` checks that each is documented) or `tests/skin_frame_http.rs` (frame options), and
      `RENDERED_BODIES` or the default layout recordings where they apply.
- [ ] New modules: the script, registered with `window.gonofModule` (with `after` where it works on another module's
      markup), `BEHAVIORS`, options in `BEHAVIOR_OPTIONS` if it takes any, both `js.ftl`, `behaviors.css`,
      [skins.md](skins.md); hide with `hidden`, restyle inside an element of the module's own.
- [ ] In `skin.css`, keep layout rules (display, grid, position, order) on frame, row and floor elements inside a
      `min-width` query, or give them their look at 900, 760 and 640px too.
- [ ] Run `skin check --builtin` often, and `node scripts/skin-lint.mjs` before a round ends: it lists what the skin
      resets without need or copies from the core.
- [ ] Write what still differs into the skin's "What … leaves out" list.

Before committing:

- [ ] `scripts/verify-skins.sh` (with `--mysql` when SQL changed).
- [ ] Split into the core, modules and skin commits, and build and test each.
