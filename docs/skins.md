# Skins

The templates are Askama, compiled into the binary, so the HTML structure of a page cannot change at run time. A skin
changes the look on top of that fixed structure, without building anything: palettes over the core color scheme, a
manifest and an optional stylesheet that the forum checks before it uses it. What a skin's stylesheet (and a member's
personal style, and page scripts) can rely on is a set of public hooks the core templates write on purpose: fixed
class names, `data-*` attributes for states, raw values next to the formatted ones, optional elements that are output
but hidden, a page data block, two script events, a declared sticky header height and unread marks. The first part
of this document describes skins, the second part ("List rows" onwards) the hooks. How the built-in skins were built,
what got in the way and a checklist for the next one are in [skin-development.md](skin-development.md).

## A skin

A skin is a directory named after its id:

```text
<id>/
  skin.toml                the manifest
  palettes/<name>.json     overrides of the core color scheme, one file per palette
  skin.css                 the skin's stylesheet, optional
```

Other files are ignored with a warning. The built-in skins live in `apps/web/skins/` and are listed under "Built-in
skins" below.

### The manifest

```toml
contract = 1                         # the skin contract this core reads; must be 1
id = "inkwell"                       # 2 to 32 lowercase letters, digits and hyphens, starting with a letter
version = "1.2.0"
name = { en = "Inkwell", fr = "Encrier" }    # by language tag; English is required
description = { en = "Flat surfaces separated by rules" }   # optional; English required when present
author = "…"                         # optional
license = "MIT"                      # optional
min_forum = "0.2.0"                  # optional: the oldest Gono Forum the skin works with
base = "default"                     # optional: what [frame], [layout] and [behaviors] leave out is the default skin's ("What a manifest leaves out")

[palettes]
default = "main"                     # palettes/main.json
variants = []                        # other palettes the administrator may choose

[frame]
nav = "top"                          # "top", or "side" for side navigation (see "Side navigation")
header_boards = true                 # false leaves the header's boards out; only with nav = "side"
masthead_height = "52px"             # optional: the declared header height (--masthead-h), 40 to 120 px
avatar_shape = "member"              # circle, rounded or square fixes every avatar; member leaves it to members
page_head = "column"                 # "column", "banner" for the page head as a band, or "wide" for a band over the side column too (see "Page head banner")
home = "threads"                     # "threads", or "boards" to open the home page with the board directory
header = "standard"                  # "standard", "compact" with the search as a button, or "rail" (see "Rail header")
thread_side_nav = true               # false leaves the side column out of thread pages (see "Side navigation")
phone_header = "brand"               # "brand", or "title" for the page's title in the header on phones (see "Phone header")
thread_participants = false          # true: the thread summary also names likes and the most active members (see "Optional elements")
thread_actions_foot = false          # true: the thread's tools after the floors instead of in the thread head (see "Frame")
like_heart = false                   # true: the like control draws a heart instead of a raised thumb
side_foot = false                    # true: the side column ends with a "More" menu of the footer's links and the theme switch (see "Side navigation")
colophon_column = false              # true: the footer ends the main column beside the side column (see "Built on Gono Forum"); only with nav = "side"

[behaviors]
enabled = ["timeline", "progress", "docked-composer"]   # built-in modules ("Behavior modules")

[behaviors.options.docked-composer]  # options of enabled modules ("Behavior modules")
preview = "wide"
```

Unknown keys are errors, and so are behavior modules this core does not have, names listed twice, and options for a
module the skin does not turn on, options the module does not take or values it does not allow. `[layout]` is
the skin's default layout: places with their blocks, written like a layout document's `places` ("Places and blocks")
and checked as strictly as a saved document, for example:

```toml
[layout]
"home.aside" = [
  { id = "me", source = "member-card" },
  { id = "pinned", source = "threads", view = "mini-list", params = { sort = "pinned" }, title = { key = "block-title-pinned" } },
]
```

A skin brings no interface text: names and descriptions are written per language, everything else on the page
is the core's. Built-in skins are the exception: their `skin.toml` writes `name` and `description` only in English,
and the names and descriptions shown in every language are the messages `skin-builtin-<id>-name` and
`skin-builtin-<id>-description` in `locales/<language>/skin.ftl` (listed in `skins::builtin_text`; a unit test keeps
the English message equal to `skin.toml`). External skins carry no translation files, so they write each language in
`skin.toml`. The manifest is stored as normalized JSON (`gonof_common_skin.manifest` and the pack).

### What a manifest leaves out

A frame key, a place or the list of modules that `skin.toml` leaves out has a value all the same, and which one depends
on `base`:

- **Without `base`**, the core's: each frame key as in the example above (the top navigation with the header's boards,
  avatars left to members, no declared header height and every other option off or at its first value), each place as
  the core default layout has it ("Places and blocks"), and no modules. This is the frame the templates had before
  skins, not the look of the `default` skin, which every site starts with and which writes its own choices (below).
- **With `base = "default"`**, the built-in `default` skin's: each frame key, each place and `[behaviors] enabled` that
  the manifest leaves out is what the `default` skin's manifest says, and where that leaves it out too, the core's.
  It is the `default` skin in effect ("Sources"): the copy compiled in when the source tree's fails its checks, and
  the core's values throughout under the stand-in, which writes nothing.
  What the manifest writes replaces the `default` skin's choice whole: a place written as `[]` stays empty, `enabled`
  is the whole list, and a module's options are the manifest's where it writes some (the `default` skin's options
  come along only for modules the skin still turns on). Palettes and the stylesheet are never inherited: the `default`
  skin has no stylesheet, and its palette is the core color scheme, which every palette is written over anyway.

Where the two differ:

| Left out | Without `base` | With `base = "default"` |
| --- | --- | --- |
| `frame.nav` | `"top"` | `"side"` |
| `frame.header_boards` | `true` | `false` |
| `frame.avatar_shape` | `"member"` | `"circle"` |
| `side.nav` | empty | `nav-site`, `nav-boards`, `nav-links` (ids `side-site`, `side-boards`, `side-links`) |
| `thread.aside` | `member-card` | `thread-reply`, then `thread.outline` in its `timeline` view (ids `reply`, `outline`) |
| `[behaviors] enabled` | none | the ten modules of the `default` skin ("Built-in skins") |

Every other frame key and place is the same either way, since the `default` skin leaves them to the core.

A manifest with `base` is stored and packed as written: the normalized JSON holds `base` and only what the manifest
writes, and the `default` skin's choices are filled in each time the skin is read. So the skin follows the `default`
skin of the Gono Forum that runs it, also after an upgrade that changes those choices, as it follows the core
stylesheets. A manifest without `base` is stored with every frame key it gets, as before `base` existed, so its pack
and content hash do not change.

The skin is checked with what it inherits, as if it had written it: a skin with `base` that writes `nav = "top"` also
writes `header_boards = true` (the `default` skin's `false` is only allowed beside side navigation), its blocks may not
reuse the ids of the `default` skin's blocks it inherits, and those blocks count towards the ten a page may show.
`base` takes only `"default"`, and the `default` skin itself has none. Gono Forum 0.3.0 and older refuse a manifest
with this key as unreadable, so a skin that uses it names a later version in `min_forum`.

`gono-forum-cli skin check` lists what the manifest leaves out of what the `default` skin writes, and what the skin gets
there instead: the core's values beside the `default` skin's without `base`, the `default` skin's with it. The list is
a note on the command line, not a warning, so it is neither stored nor confirmed on import. A site's or a domain's
layout document still comes before the skin, inherited places included; the layout editor shows those as the skin's.

### Palettes

`frontend/styles/themes/default.json` is the core color scheme (see [styles.md](styles.md), "Color scheme"). A skin
palette has the same three objects and lists only what it changes:

- `shared` changes both modes, `light` only light mode, `dark` only dark mode. (In the core scheme, `dark` lists only
  what differs from light; in a skin palette each object overrides its own mode, so a light-mode override never
  leaks into dark mode.)
- Every token keeps the core's position; tokens the core does not have are ignored with a warning, since no core
  stylesheet reads them.
- Some core tokens refer to others ([styles.md](styles.md), "Color scheme"): the accent's colored text (`--link`,
  `--info`, `--mark-soft-text`, `--info-soft-text`) is `var(--accent)`, and `--primary-border` and `--mark` are
  `var(--primary-bg)`. A palette that changes `--accent` or `--primary-bg` changes them too, unless it writes them.
- Values are single CSS values that the stylesheet checker accepts on their own (colors, `transparent`, `var()` of
  other tokens, shadows, `color-mix()` and the like), without braces, semicolons, `!`, `<`, `>` or `url()`.
  References to tokens that do not exist and reference cycles are errors. Names under `--gonof-` are reserved for the
  core.
- A palette may be written over another palette of its skin, with `"extends": "<name>"` beside the three objects. It
  then lists only what it changes from that palette: the server merges the core scheme, then the palette named, then
  this one, object by object as above (its `shared` changes both modes, also where the other palette set the token
  for one mode). A skin's variants are usually its default palette with another accent or stronger lines, and are
  written this way:

  ```json
  { "extends": "main", "shared": { "--brand-text": "var(--primary-text)", "--brand-hover-bg": "var(--primary-hover)" } }
  ```

  The palette named is another of the skin's `palettes/` files that extends none itself (no chains, and not the
  palette itself), or the skin is refused. It need not be one the manifest names: a palette that only serves as the
  ground of others is not warned about as unused. A palette without `extends` is read and stored as before. Gono Forum
  0.3.0 and older refuse a palette with this key as unreadable, so a skin that uses it names a later version in
  `min_forum`.

The server merges each palette onto the core scheme and writes the same three rules the build used to write: light
values on `:root[data-palette="<name>"]` (and on `:root` without `data-palette` for the skin's default palette), dark
values under `[data-theme="dark"]`, and dark values again inside `@media (prefers-color-scheme: dark)` when
`data-theme` is neither `light` nor `dark` (`skins/palette.rs`).

### Packs

To move a skin into the database it is packed into one file: `gono-forum-cli skin pack <dir>` checks a skin directory
and writes `<id>-<version>.skin.json` (or `--output=<file>`), a JSON object with `format` (`gono-forum-skin`), the
normalized `manifest`, the `palettes` by name and the stylesheet text as `css`. The same skin always packs to the same
bytes; the pack's SHA-256 is its content hash. `gono-forum-cli skin check <dir|file>` runs exactly the checks of an
import and lists every problem and warning; `--builtin` applies the rules of built-in skins. Neither needs a database.

### Limits

The same for every source, so any skin can be packed and imported again: the stylesheet at most 256 KiB as written,
comments included; all palettes together at most 128 KiB as stored; the manifest at most 16 KiB; a pack file at most
1 MiB; at most 10,000 rules in the stylesheet.

### Built-in skins

Built-in skins follow every rule of [styles.md](styles.md) ("Two kinds of rules"), which `skins::tests` checks for each
of them, and use only the hooks below, so they show what a skin can do without changing the templates. Any site can
choose them at `/manage/skins`.

**Versions.** A skin's `version` is only recorded: in a site's or domain's choice (`based_on`, "Choosing a skin"), in
the comment that heads its compiled stylesheet (so a new version also gets a new address), in a pack's file name, on
the admin page and in the log of an import. Nothing compares two versions of a skin, and `min_forum` is about the core.
A built-in skin's version is counted from the last release of Gono Forum, once per release:

- the minor version goes up (1.0.0 → 1.1.0) with the first change since that release to what the skin shows or
  brings: its stylesheet, a palette's values, its frame, places or modules, a palette added; for `default`, which has
  no stylesheet or palette of its own, the default look and its manifest;
- the patch version goes up (1.1.0 → 1.1.1) when the only changes since are fixes that bring back what the skin meant
  to show;
- the major version goes up (1.x → 2.0.0) when something a site's saved choice names goes away or changes its
  meaning: a palette removed or renamed (the site falls back to the default palette), or another skin contract.

Writing a palette over another (`extends`) or a manifest over the `default` skin (`base`) changes how the files are
written, not what the skin shows, and counts only where what it shows changes. An external skin may number its
versions as it likes; the same rule is a fair one to follow.

#### `default`

**Look.** The standard look: the core color scheme unchanged and no stylesheet. It is what the other three built-in
skins have in common ("What the built-in skins share" below): a white page without cards, the navigation in a column
at the side, round avatars with capital initials on strong grounds, flat topic rows with each thread's board as a badge
in the board's color, and flat posts with quiet actions at their end.

**Frame, layout and behavior modules.** Side navigation without the header's boards, round avatars, the page head in
the column, the thread list as the home page, the standard header.

- `side.nav`: `nav-site` (the site's own destinations, the new-thread entry first), then the board tree under its
  heading, each board with its glyph in its color, then the header's navigation entries (`nav-links`, which show
  only when the site has a navigation document, see "Core blocks"), so a site's own navigation keeps a place;
- `thread.aside`: `thread-reply`, then `thread.outline` in its `timeline` view, which stick together;
- every other place follows the core default layout ("Places and blocks"): the home page, board pages, the member lists
  and the member center keep the blocks of their asides.

A skin with `base = "default"` takes this frame, these places and these modules for whatever its manifest leaves out
("What a manifest leaves out"), so this manifest, as the copy in effect has it ("Sources", "The `default` skin in
effect"), is what such a skin gets whenever it is read.

The modules `timeline`, `progress`, `autohide-header`, `docked-composer`, `post-tools-menu`, `infinite-scroll`,
`list-menus`, `inline-replies`, `share` and `search-suggest`: those two or more of the other built-in skins turn on.

**Palettes.** `default`

#### What the built-in skins share

`atrium`, `harbor` and `ledger` each follow another forum's default look, and what two or more of them chose alike is
the core's own default, so a skin starts from it and writes only what it does otherwise. The rule held for what a skin
shows and how it draws it; where two skins hid something that nothing else on the page says (a post's level, the
thread head's counts), the default look keeps it.

- **Frame, layout and modules** (the `default` skin's manifest): side navigation without the header's boards and round
  avatars (all three; a member's own choice of shape applies again under a skin that leaves it to members); the
  site's destinations (`atrium`, `ledger`) and the board tree (`harbor`, `ledger`) in the side column, and after them,
  as `ledger` has them, the header's navigation entries, which would otherwise show nowhere on wide screens; the Reply button (`atrium`, `harbor`) over the timeline (all three) in the thread page's aside; the modules
  `timeline`, `progress`, `docked-composer`, `post-tools-menu` and `infinite-scroll` (all three), `autohide-header` and
  `list-menus` (`atrium`, `harbor`), `inline-replies` (`atrium`, `ledger`), `share` and `search-suggest` (`harbor`,
  `ledger`). The three empty the asides of the home page and of board pages; the default look keeps their blocks.
- **Thread lists** ("List rows"): the board badge at the end of a row in the board's color, in place of the meta
  line's board (all three); the pin and lock icons (all three), the pin in place
  of the "Pinned" tag (`harbor`, `ledger`); the author shown by the avatar, the name kept for screen readers (all
  three); the poster avatars (`atrium`, `ledger`); a pinned thread's opening lines (`harbor`, `ledger`); titles in the
  strong text color (all three) at weight 400 (`harbor`, `ledger`), an unread title heavier instead of the dot
  (`harbor`, `ledger`); rows without a ground of their own; a thread's page links with the small controls' 4px corners
  (`atrium`, `ledger`); the toolbar's tabs as buttons (`atrium`, `harbor`); on phones no views (all three) and no
  board strip beside side navigation.
- **Thread pages** ("Thread pages"): the board badge in the head (all three) in place of the breadcrumb (`harbor`,
  `ledger`); the head's Reply button where the aside folds away (`atrium`, `harbor`); the opening post's Reply, the
  Reply and Quote icons, the avatar of the author a reply answers and the link to a reply's own replies (`atrium`,
  `ledger`); a post's actions as quiet buttons at its end (all three); nested replies on a rule at their start edge
  (all three); no link to the other view on each reply (all three); quotes on a ground (`harbor`, `ledger`); the
  timeline's heading in the aside for screen readers only, before its module has drawn it too (all three).
- **Members**: a member's head without a card (`atrium`, `ledger`), a 96px avatar (`harbor`, `ledger`) beside a 28px
  name (all three), the counts as one line (`harbor`, `ledger`) in the body font (all three); log in and sign up with
  their tabs as the card's title (`atrium`, `harbor`) at its top edge, with no gap left for the heading that only
  screen readers read (all three).
- **Surfaces and controls** ([styles.md](styles.md)): the list pane, the thread, its replies, the reply box, the board
  head, the board directory and the blocks of an aside and of the side navigation without cards (all three); an aside
  without blocks folded away (all three); 4px corners on buttons, inputs and small controls (`--r-sm`, all three;
  `--r-input`, `harbor` and `ledger`).
- **Colors** (the core color scheme): a white page ground in light mode, no shadow under surfaces, the brand as plain
  text, initials in white on strong grounds, favorites in the warning color (all three); reactions in the accent
  (`atrium`, `harbor`), code blocks on the alternate ground (`atrium`, `ledger`), grey secondary buttons (`harbor`,
  `ledger`); and the board colors and glyphs in badges, the board tree, the board head and the board directory (all
  three).

What stays a skin's own is in its section below: `atrium`'s rails, board directory home, stat boxes and teasers;
`harbor`'s bands, thread pages without the side column and phone header; `ledger`'s columns under heads, thread
summary, tools after the floors and its sixteen modules of its own.

#### `atrium`

**Look.**

- A white page between two light grey rails, wider than the default look's (`--container` 1320px) and with 16px body
  text, round avatars with capital initials.
- Lists are flat rows divided by rules: the title on its own line, then the tags (a locked thread's lock icon first),
  the board as a badge in its color with its glyph and the time the thread began (the optional `row-tagline` with its
  `.board-chip` and `row-meta__started`, in place of `row-end`; on a board's own page only rows of a child board keep
  the badge), the author's name kept for screen readers; likes, replies and views as stat boxes, each number over its
  word (the optional `row-meta__likes` and `row-meta__word`), and beside a rule in the board's color the last reply as a
  teaser: the last replier's avatar (the latest of `row-posters`) and the time over two lines of the reply (the optional
  `row-last-excerpt`; a row without them keeps the replier's name over the time), folded back into the line of labels
  from 900px down without the likes, the words and the starting time; on phones the line under the title keeps only the
  labels (the pin icon instead of the pinned tag), the board badge, the replies and the time of the last activity as
  plain figures.
- The sort and category filters are two menus (the `list-menus` module) in a bordered bar that sticks at the top of the
  window, with the new-thread button at its end, for visitors the optional one that asks them to sign in
  (`list-toolbar__compose--guest`).
- The board directory shows each board's glyph on a square in its color (a dot on a neutral square for a board without
  one), its child boards in two columns after small arrows, its threads and posts as stat boxes (the optional
  `row-meta__posts` in place of the posts today, as in the board head and the forum directory) and its latest thread as
  the same teaser (the poster's avatar and when, the name kept for screen readers, then two lines of the last reply, the
  optional `board-dir__last-excerpt`; the thread's title stays as the link over the teaser for screen readers, and in
  view while the thread has no replies); on phones a board's counts are one line of figures and its latest thread one
  line, the title before the time, and the home page leaves out the board strip.
- Unread threads have their title in the accent and show the `row-unread` words as a badge instead of the dot.
- A board page opens with the optional trail to the home page (a top-level board's `nav.crumbs[data-optional]`), the
  board's glyph on a 60px square beside its name (`board-head__glyph`) over its counts as badges (the
  optional `board-head__counts`), then its child boards as the directory's rows (the `boards` block in its `rows` view),
  so the child boards' tabs over the list are left out; the forum directory (`/forums`) marks each board the same way.
- The rows of the other lists in a pane (a member's space, the member area) start at the pane's edge, like its tabs.
- Thread pages show under the title one line with the thread's board as the same badge (`thread-head__board`, beside the
  breadcrumb's link), the tags and the counts, among them the number of members who posted (the optional
  `thread-stats__posters`), hang the posts on a vertical rule with the avatar on it, a green dot on the avatars of
  authors who are online and a grey one on the others' (the `online-status` module), over a reply to another post that
  post's author's avatar and the start of what it says (`floor__context-avatar` and the optional
  `floor__context-excerpt`), and in the flat view a "Show replies" button under a reply with nested replies, which opens
  them under it (`floor__replies` and the `inline-replies` module), and show the Reply and Quote icons,
  with each post's other tools in a menu behind a toggle at the end of its actions (the `post-tools-menu` module); a
  reply's link to its floor in the other view is left out, since the switch over the replies does that.
- The Reply button heads the aside over the timeline (its heading for screen readers only), and the two stick together
  at the top of the window; from 760px down, where the aside folds away, the thread head shows its Reply
  button.
- Log in and sign up have no card: the tabs read as a 28px title.
- A member's space opens without a card, a 128px avatar beside a 28px name over the counts as boxes.

**Frame, layout and behavior modules.** The rail header ("Rail header"): side navigation without the header's boards, on
wide screens as a rail of the site's destinations at the start edge, which the reader can widen to show their names (the
`rail-expand` module), with the header's tools in a rail at the end edge, on phones a bar at the bottom; round avatars,
the page head in the column, the board directory as the home page.

- `side.nav`: `nav-site`;
- `page.head.board`: `board-head`, then `boards` in its `rows` view with `parent: "current"`, counts and latest threads;
- `home.aside` and `board.aside`: empty, and an aside without blocks folds away;
- `thread.aside`: `thread-reply`, then `thread.outline` in its `timeline` view.

The modules `timeline`, `progress`, `autohide-header`, `docked-composer`, `post-tools-menu`, `rail-expand`,
`online-status`, `infinite-scroll`, `list-menus` and `inline-replies`.

**Palettes.** `main` (blue, default); `forest`, `plum`, `teal` and `slate` change the accent, each in light and dark
mode with the same grounds and text.

#### What Atrium leaves out of Harmony

`atrium` takes after Harmony, NodeBB's default theme, as far as Gono Forum has the parts for it. What it still leaves
out, so the work can start again from here:

- **Features Gono Forum has no counterpart for**:
  - votes on every post, up and down, with the score between the arrows (Atrium's lists count the opening post's
    likes instead), and sorting a thread's posts by oldest, newest or most votes;
  - emoji reactions under a post;
  - the number of members watching a thread, and a feed of one thread (feeds are per site and per board);
  - a cover image over a member's profile;
  - pages of popular threads, of all members and of tags;
  - a thumbnail of the thread's first image at the end of a list row;
  - lines between posts for what happened to the thread (pinned, moved, locked, and by whom).
- **Close, but not the same**:
  - Harmony's button under a post with replies names their number, with the repliers' avatars and the time of the
    last; Atrium's "Show replies" has none of them, not even the number, since a post's count of replies only ever
    goes up (hidden and withdrawn replies stay in it).
  - Harmony shows a thread's posts in time order; under Atrium a thread opens in the site's default view, which is
    nested unless the site chose the flat one.
  - Harmony's thread aside is about 170px wide; Atrium's keeps the layout's width.
  - A member's space keeps its navigation on the end side: at the start edge the order of its tabs for the keyboard
    would differ from the order on screen.
- **Left out on purpose**: the widgets on a NodeBB site's home page belong to that site, not to the theme.

#### `harbor`

**Look.**

- A white ground with flat surfaces.
- Topic lists are flat rows with each row's board as a label in the board's color at the end of the row and a reply
  count column; under the title, the last reply's poster and when (the author's name kept for screen readers where there
  is a reply, since the avatar shows the author); pinned and locked threads carry the pin and lock as round badges on
  the avatar's start edge (instead of the pinned tag), a pinned thread two lines of its opening post
  (`row-opening-excerpt`), unread rows a bold title and count instead of the dot.
- The sort and category filters are two grey menus (the `list-menus` module), without the toolbar's new-thread button
  (the side column and the phone header have one), and more rows load as the reader nears the end (`infinite-scroll`).
- The header's search field suggests threads and members as the reader types (`search-suggest`), and members get a bell
  that opens their notifications in a panel (`notification-menu`) and their name beside the avatar (the optional
  `account-nav__name`).
- The home page opens under a welcome band with the site's name and description, centered in the hero colors, which the
  reader can close (`hero-dismiss`); board pages open under a band in the board's color with its glyph and its name in
  bold at the start; both bands span the page to the window's edges, over the board column too.
- The side column holds the new-thread button (in the board's color on a board's pages), the link to all threads, the
  boards with their glyphs (a board's child boards only under the board being read) and the link to the forum directory.
- Thread pages leave the board column out: the title band in the board's color (`article.thread`) heads the posts with
  the thread's board as a tag in reverse (`thread-head__board`, in place of the breadcrumb) over the title
  and the thread's tools, without the labels and counts; the aside holds the Reply button, a Share button (`share`) and
  the timeline with its ends named (the optional `timeline__end-label`), sticking under the top of the window; posts sit
  beside a 64px round avatar with a rule between them, their header the name and the time (a link to the floor, so the
  floor number, the level and the opening poster's mark are left out), a reply's context as a grey tag as wide as its
  words, who replied to each post (`repliers`) and, for members, who liked it (`likers`), and each post's tools in a
  menu (`post-tools-menu`); each reply's link to the other view is left out.
- The forum directory is a grid of tiles in each board's color, with the board's child boards as names and its latest
  thread at the foot (the optional `row-latest`); a member's space opens with its head in the band across the page, a
  96px avatar and the counts as one line; log in and sign up are a card with the tabs as its centered title and the
  links in a grey foot.
- On phones the header shows a back button, the page's title, a search button and a new-thread button, a row's board
  label shares the line under its title with the meta, and the page links and the board strip are left out.

**Frame, layout and behavior modules.** Side navigation without the header's boards (the drawer holds them on thread
pages at every width); round avatars; the page head as a band across the page (`page_head = "wide"`); the thread list as
the home page; thread pages without the side column (`thread_side_nav = false`); the phone header with the page's title
(`phone_header = "title"`).

- `side.nav`: the board tree (with its optional link to all threads shown, and its link to the forum directory);
- `page.head.home`: `site-intro`;
- `home.aside` and `board.aside`: empty;
- `thread.aside`: `thread-reply`, then `thread.outline` in its `timeline` view.

The modules `timeline`, `progress`, `autohide-header`, `docked-composer`, `list-menus`, `infinite-scroll`,
`hero-dismiss`, `share`, `likers`, `repliers`, `post-tools-menu`, `search-suggest` and `notification-menu`.

**Palettes.** `main` (slate, default); `contrast` strengthens secondary text, lines and field borders; `colored` draws
the header in the main color.

#### What Harbor leaves out of Flarum

`harbor` takes after Flarum's default look, as far as Gono Forum has the parts for it. What it still leaves out:

- **Features Gono Forum has no counterpart for**:
  - several tags on one discussion, primary and secondary, where a thread here has one board;
  - the scrubber's count of unread posts;
  - a "Load more" button under a list; more rows load as the reader scrolls (`infinite-scroll`);
  - the phone header's title as a menu of the lists, and its place in the thread ("1 of 4 posts") on thread pages;
  - group badges on the avatars, and lines between posts for what happened to the discussion;
  - a reply placeholder with the reader's avatar at the end of the posts; the docked reply bar (`docked-composer`)
    stands in for it.
- **Close, but not the same**:
  - Flarum's title band over a discussion spans the page; here it heads the posts' column, beside the aside, since the
    thread head sits inside the posts' column, and it keeps the thread's tools (follow, move), which Flarum puts in
    a menu of the aside.
  - Flarum's profile band takes a color from the avatar, with the profile's sections at the start edge; here it is in
    the hero colors, and the sections stay on the end side, since at the start edge their order for the keyboard
    would differ from the order on screen.
  - Flarum's notifications open in a dropdown on phones too; here, from 760px down, the drawer leads to the
    notifications page.
  - Flarum's tags page lays the side navigation out as a row over the tiles; here the side column stays.
- **Left out on purpose**:
  - a post's actions showing only while the pointer is over it: the style guide keeps them visible ([styles.md](styles.md));
  - 13px text and a 260px side column: the style guide fixes body text at 15px and the side column at 200px;
  - log in and sign up as a dialog over the page: they are pages of their own, which work without JavaScript, and their
    fields keep visible labels rather than placeholders.

#### `ledger`

**Look.**

- After Discourse's Foundation theme: flat white pages ruled into columns, no cards, thin rules between items, small
  square corners and filled guest buttons.
- Topic lists are columns: the pin and lock icons (instead of the pinned tag) and the title over the board badge (the
  board's glyph in its color, or a square where it has none, `row-end`; on a board's own page only rows of another board
  keep it) and the labels (categories as a colored dot and a name), a pinned thread's first three lines under them
  (`row-opening-excerpt`), then the posters (`row-posters`, the author and up to four recent posters as small
  round avatars, the latest ringed; on phones the author's avatar alone), the replies as a bold count, views and
  activity, under the optional column heads (`rows-head`) and without the counts' icons, busy counts (`data-heat`) in
  amber, orange and red; unread titles are a step heavier, with the number of new replies as a small count where it is
  known (beside the labels, on phones on a line of its own under them), and the titles of threads read to their last
  floor are grey (`is-read`, "Unread").
- Rows have no page links: more rows load as the reader scrolls (`infinite-scroll`), and a button over the list says
  when newer threads wait (`new-threads`).
- The home page opens with a welcome over a search field (the `site-intro` block with its optional welcome and search).
- The sort tabs are plain words with the current one in the accent, the forum directory the last of them (the optional
  `tabs__item--boards`); on phones the rows show the bare reply count and the board strip is left out (the drawer lists
  the boards).
- Times read as Discourse writes them ("3 h", "2 d", "Aug 28", `short-dates`).
- A board's page opens with its head as a band in the board's color, the glyph, name and description centered and the
  follow, hide and block controls behind a bell at its end (`head-menus`); the forum directory opens with the same tabs
  (the optional `forum-directory__tabs`, its heading for screen readers only) over boxes three to a row across the main
  column, each with a start edge in its board's color, the board's glyph before its name and the child boards as a line
  of glyphs and names.
- Numbers are in the body font with even widths.
- The header's search panel suggests threads and members (`search-suggest`), members' notifications join their account
  menu, with the unread count on the avatar (`account-notifications`), and once a thread's title has scrolled away the
  header shows it with the board badge (`header-title`).
- Posts are flat, with a 48px round avatar; the head has the author's name in muted bold and, on the end side, whom the
  post answers (the reply tag with the answered author's avatar, `floor__context-avatar`; on phones on a line of its
  own) and the time, without the floor number, the view switch, the level and the author tag; the actions sit on the end
  side, Quote and the bookmark as icons only, the like as a heart (`frame.like_heart`), red once pressed
  (`--reaction-active`, as Discourse draws a liked heart), and counts of nothing left out (`data-zero`), the post's
  tools in a menu (`post-tools-menu`) that also holds the bookmark, the downvote, the tip and Quote, a button that
  copies the floor's link before it (`post-menu`), and Reply last, the opening post's too; for members a post's likes
  are a button before the heart that shows who liked it (`like-count`).
- In the flat view a reply's nested replies open under it (`inline-replies`), and a member's name or avatar opens their
  card (`user-card`).
- Selecting text in a post offers to quote it (`quote-selection`), and keys move through threads and floors
  (`shortcuts`).
- The thread head shows the title, after the pin and lock icons of a pinned or locked thread (`thread-head__icons`, in
  place of the pinned tag), over the board badge (`thread-head__board`, in place of the breadcrumb) and the tags, a
  plain thread's category left out; the thread summary (`thread-summary`) follows the opening post in place of the
  head's counts: replies, views, likes, the members who posted and the avatars of the most active
  (`frame.thread_participants`), the reading time and the links, then the link to the most liked replies
  (`thread-summary__top`) and the switch between the nested and flat views at its end in place of the replies head, and
  comes again after the floors of a thread with ten replies or more.
- After the last floor come the thread's tools, follow, move, Share (`share`) and Reply last
  (`frame.thread_actions_foot`), then the board's latest threads as a table ("Related threads").
- The docked reply box has no bar while it is closed and holds no unfinished reply: the Reply buttons open it, the one
  under the timeline among them; it is as wide as the main column's measure under a rule in the accent, its head on one
  line, the live preview beside the field from 900px up and Cancel a plain word; the new-thread buttons open a new
  thread in the same box, its title and board on one row.
- A member's head is flat: a 96px avatar, the name large and the counts in one line, messages and following beside it
  and blocking and reporting behind "more" (`head-menus`), and their activity lists the title in the link color over the
  board's glyph and name and the time; member pages have no aside, nor have the member center (whose card becomes a head
  with its links as tabs), ranks, friend links, verified members and member search.
- Error pages have the way home as a button.
- The footer ends the main column (`frame.colophon_column`).
- The side column lists a member's own threads and messages and the staff's content management after the site's
  destinations (the `nav-site` block's optional entries), and ends with a "More" menu of the footer's links, the theme
  switch and the shortcuts button (`frame.side_foot`).
- On phones a floor's 40px avatar stands beside the name and the time and the post takes the whole width, Reply is its
  icon alone, a thread page's header begins with a way back to its board (the optional `masthead__back--thread`), and
  a floating button shows the floor being read and opens the timeline (`floor-position`).
- In a post a quote of a post is one box under the quoted post's name (`post-quote__head`), a mention a grey pill
  (`mention`), a table ruled across only, a code block has a copy button (`code-copy`) and an image opens over the
  page (`image-viewer`); "Edited" is a pencil (`floor__edited-icon`).
- The newest-replies lists mark the reader's last visit (`last-visit`) and end by saying so (`list-end`), and a thread
  ends with where to read on (`thread-more`).
- The timeline's first end and handle name the day and its last end how long ago (`short-dates`).

**Frame, layout and behavior modules.** Side navigation without the header's boards, round avatars, the page head in the
column, the thread list as the home page, the compact header ("Compact header"), the thread summary's likes and people
(`thread_participants = true`), the thread's tools after the floors (`thread_actions_foot = true`), the heart
(`like_heart = true`), the side column's foot (`side_foot = true`) and the footer in the main column
(`colophon_column = true`).

- `page.head.home`: `site-intro`;
- `side.nav`: `nav-site` (the site's own destinations, without the new-thread entry and the forum directory), the board
  tree (a small "Forums" heading, which `side-sections` makes a toggle that folds the section, and its link to the forum
  directory shown; each board with its glyph, or a square, in its color; without the tree's new-thread button and its
  link to all threads) and the header's navigation entries (which show only when the site has a navigation document, see
  "Core blocks");
- `home.aside` and `board.aside`: empty, so the list columns take the whole main column;
- `thread.aside`: the timeline alone, its heading for screen readers only;
- `thread.foot`: `threads` of the thread's board in the `table` view, newest replies first, "Related threads";
- `site.aside` and `member.aside`: empty.

Twenty-four modules: `timeline`, `progress`, `header-title`, `docked-composer`, `side-nav-toggle`, `post-tools-menu`,
`infinite-scroll`, `search-suggest`, `account-notifications`, `share`, `like-count`, `side-sections`, `quote-selection`,
`shortcuts`, `new-threads`, `floor-position`, `inline-replies`, `user-card`, `short-dates`, `post-menu`, `head-menus`,
`code-copy`, `image-viewer` and `last-visit`; `docked-composer` with `preview = "wide"`.

**Palettes.** `blue` (default); `teal` and `indigo` change only the accent; `contrast` darkens text, rules and borders.

#### What Ledger leaves out of Discourse

`ledger` takes after Discourse's Foundation theme (meta.discourse.org shows it under its own brand, "Meta Branded",
whose violet ground and rounded white cards are Meta's, not Foundation's). What it still leaves out:

- **Features Gono Forum has no counterpart for**:
  - the Hot and Top lists, the latter by period, and sorting a list by a column head; the lists here sort by newest
    replies or threads, pinned and featured;
  - category and tag menus at the start of a list's toolbar; the side column lists the boards;
  - a category's notification levels (watching, tracking, normal, muted): a board here is followed, hidden from the
    lists or blocked, which the bell's menu offers;
  - group flair on the avatars, users' titles and full names beside their usernames, and a post's count of edits;
  - a member's summary page (top topics and replies, the members they reply to most, the categories they post in),
    their badges, the groups and the member directory;
  - reading state kept by the server: Discourse's new and unread tabs and counts, and opening a topic where the
    reader left off on any device; here what was read is kept in each browser ("Unread");
  - full-text search: Discourse searches the posts and shows the matching words in an excerpt of each; here the
    search reads the titles, so the matches are marked there;
  - the new topics banner's live push: here the list asks every minute (`new-threads`).
- **Close, but not the same**:
  - The reply tag names whom a post answers with "Reply to … · #n" and the floor number; Discourse writes the name
    alone, and its "2 replies" open under a post in the flat view only, where Gono Forum also has the nested view.
  - The most liked replies are the replies with likes, most liked first, at most 20; Discourse's "Top replies" ranks
    a topic's posts by a score of likes, reads and replies.
  - The reading time counts characters, 500 a minute, and the links each "://" of the posts' source.
  - The new topic box holds the new-thread page's form, its thread types and their settings under the editor;
    Discourse's composer has the title, category and tags over the editor and nothing else.
  - Who liked a post is a line of names; Discourse shows their avatars.
  - The user menu has two tabs, the notifications and the member's links; Discourse's also has tabs for replies,
    likes, messages and bookmarks.
  - The phone timeline opens as a sheet along the bottom; Discourse's covers the page.
  - The "Built on Gono Forum" line ends the main column as Discourse's "Powered by Discourse" does, and no skin may
    hide it ("Built on Gono Forum").
- **Left out on purpose**:
  - Meta's brand: the violet ground, the rounded white cards and the mobile footer bar it is trying out; the
    category banner is one of Meta's theme components, which Ledger takes up for its board heads;
  - plugins of Meta's: reactions with emoji, translations, ads, AI summaries, boards and events.

## Sources

| Source | Where | Read | When it fails its checks |
| --- | --- | --- | --- |
| Built in | `apps/web/skins/<id>/`, compiled in by `build.rs` like the translations; a source build reads the same directories from the source tree instead | Once per process; a source build again whenever the instance directory is read | A unit test fails (`skins::tests`); at run time it is unusable and logged, except `default` ("The `default` skin in effect") |
| Imported | `gonof_common_skin`, one row per id, imported at `/manage/skins` | With the process cache, checked again on every load | The import is refused with every problem listed; a row that no longer passes (edited by hand, rules changed) is unusable and logged |
| Instance directory | `$GONOF_HOME/skins/<id>/` (in a source build, `skins/` in the source tree) | At start and after "Rescan", an import or a delete (a broadcast reaches every process) | Unusable, listed with its problems and logged |

- **Priority**: built in, then imported, then the instance directory. Of skins with the same id, only the one from the
  highest source that has the id is usable, even when that one fails its checks; `/manage/skins` says which source
  shadows the others. To work on a skin in the instance directory, give it another id or delete the imported copy.
- **Several machines**: imported skins are shared through the database; each machine reads its own instance directory,
  and a skin there is only usable on the machines that have it. Back up `skins/` with the instance (see
  [install.md](install.md), "Files to back up").
- **Working on a built-in skin**: a release package (`bundled`) has the copies `build.rs` compiled in. A source build
  reads each built-in skin's directory under `apps/web/skins/` when the process starts and whenever it reads the
  instance directory again ("Rescan" at `/manage/skins`), so a change to its `skin.toml`, `skin.css` or palettes shows
  without building again; the ids are those compiled in, so a new built-in skin needs a build, and a directory that is
  gone keeps its compiled copy.
- **The `default` skin in effect**: every site starts with `default` and every choice that cannot be used falls back
  to it, so it is never unusable. The first of these that passes its checks is in effect, and each step past the first
  logs an error that says why:
  1. its directory in the source tree, in a source build while the directory is there;
  2. the copy compiled in, which the unit tests check in every build (`skins::tests`), so a source build whose
     `apps/web/skins/default/` fails its checks still shows the look of the last build;
  3. a stand-in: the core frame (what a manifest gets that writes no frame, places or modules, "What a manifest leaves
     out"), the base palette and no stylesheet, with the version `0.0.0-stand-in`, so a choice saved meanwhile and the
     stylesheet's comment show that it was no release of `default` ("Versions").

  `/manage/skins` lists the one in effect as `default`, with the problems of the copies that failed before it. A source
  build chooses again whenever it reads the built-in skins again, as the files change. Pages that use the built-in
  default where no skin can be read (the admin area's skin pages, a catalog that cannot be read) keep the one chosen
  when the process first needed it. Skins with `base = "default"` take what they leave out from the one in effect, so
  under the stand-in they get the core's values, as without `base`.
- **Broken at run time**: when the chosen skin cannot be used (deleted, shadowed, failing its checks after an upgrade,
  or the catalog cannot be read), pages use the built-in `default` and an error is logged, at most once a minute per
  skin. A skin never turns a page into an error.

## Two kinds of rules

Every skin is checked when it is read: the manifest, every palette and the stylesheet (`css_check.rs`, the same
checker as members' personal styles, and `skins/palette.rs`). Built-in skins ship with the core and must follow every
rule of [styles.md](styles.md); imported and instance skins are the administrator's choice, so only the rules that
keep the site safe and the "Built on Gono Forum" line block them, and the rest are listed as warnings.

| Rule | Built in | Imported, instance |
| --- | --- | --- |
| Nothing that issues a request: `url()`, `image-set()`, `@import`, `@font-face`, at-rules other than `@media`; no backslash escapes or control characters; functions only from a list | Blocks | Blocks |
| No `position: fixed`; `content` only `""`, `none` or `normal`; `z-index` only `auto` or -1 to 20 | Blocks | Blocks |
| No `!important`; no `--gonof-*` variables | Blocks | Blocks |
| "Built on Gono Forum": no selector naming `colophon`; none of the guarded properties on `html`, `body`, `footer`, `:root` or `*`; the footer colors legible (see below) | Blocks | Blocks |
| Open blocks, comments or strings at the end of the stylesheet | Blocks | Blocks |
| Header sizes that `router/nav_fit.rs` measured: font size, letter and word spacing, padding, margin, border widths, widths and gaps on `masthead*`, `forum-more*`, `theme-switch*` and `.container`; `frame.masthead_height` | Blocks | Warns |
| Visible focus: no `outline: none` (or `0`) on `:focus` rules | Blocks | Warns |
| The post actions stay visible: no `opacity` or `visibility` on `actions-bar` | Blocks | Warns |
| Media queries only `max-width` at 900, 760, 700, 640, 480, 420 or 1099 px, `min-width` one pixel above them (901, 761, 701, 641, 481, 421 or 1100 px), `prefers-reduced-motion` and media types | Blocks | Warns |
| Logical properties: no `left`, `width`, `margin-left` and the like | Blocks | Warns |
| The fixed values of the style guide: weights 400, 500 and 600; radii 0, 4, 6, 8, 12, 9999 px and 50%; borders 0, 1 and 2 px; body text 15px, or 16px for a skin with larger text, with a line height of 1.75; the design variables (`--r*`, `--container` at 1200 or 1320 px, `--sidebar-w`, `--side-nav-w`, `--gap`, `--post-image-max`, `--masthead-h`, `--sticky-top`, `--safe-*`) | Blocks | Warns |
| Selectors that depend on `aria-label`, `title` or child positions (`:nth-child()`, `:first-child`, …) rather than the classes listed below | Blocks | Warns |
| Contrast (see below) | Blocks | Warns |
| A built-in skin's `skin.toml` writing a name or description in a language other than English, or no `skin-builtin-<id>-*` messages for its id | Blocks | — |
| A palette token the core does not have; a palette file the manifest does not name and no named palette extends; a file that is not part of a skin | Warns | Warns |

Problems are stored and listed as codes with their values (`gonof_common_skin.warnings` holds the warnings the
administrator confirmed on import) and worded in the reader's language when shown.

### Contrast

Each merged palette is checked in light and dark mode. Colors written as hex, `rgb()`, `hsl()`, `oklab()`, `oklch()`,
named colors or `transparent` are evaluated, translucent ones laid over the ground they sit on; other forms
(`color-mix()`, `light-dark()`) cannot be checked, which counts like a failed pair.

- Text 4.5:1: `--text-strong`, `--text`, `--text-muted` and `--text-subtle` on `--bg`, `--panel`, `--panel-alt`,
  `--panel-hover`, `--input-bg` and `--secondary-bg`; `--primary-text` on `--primary-bg` and `--primary-hover`;
  `--secondary-text` on `--secondary-bg`; `--input-text` and `--input-placeholder` on `--input-bg`; `--link` on `--bg`
  and `--panel`; `--hero-text` on `--hero-bg`.
- Controls 3:1: `--input-border` on `--input-bg`, `--panel` and `--bg`; `--focus-ring` on `--bg` and `--panel`.

### Built on Gono Forum

The footer line "Built on Gono Forum" (`.colophon__legal` with the link `.colophon__brand`) is written in English on
purpose and is the same in every language ([translating.md](translating.md)). No skin can hide, move, shrink or cover
it: the checker refuses selectors that name `colophon` and the guarded properties (display, visibility, opacity,
filters, transforms, clipping, masks, overflow, maximum height, content visibility, zoom) on `html`, `body`, `footer`,
`:root` and `*`; the `guards` layer fixes those properties on the line and on every box around it, puts the line at
`z-index: 21` (skins stop at 20) and removes pseudo-elements on it; and each skin's stylesheet fixes the line's text,
link and ground colors to its palette's `--text-muted`, `--text` and `--panel`, which must be plain colors with 4.5:1.
This is a rule of the skin layer, not a licence term: changing the source and building it yourself is another matter.

Where the line stands is the core's: under the page by default, or, under a skin with side navigation and
`frame.colophon_column = true`, at the end of the main column beside the side column, where Discourse writes "Powered
by Discourse" under its lists (`.site-frame > .colophon`: the footer takes the main column's width without its band,
and the whole column where the side column folds away). The same guards hold there.

## Cascade layers

`forum.css` begins with `@layer guards, core, skin, member;` and every stylesheet of a page goes into one of them:

| Layer | Holds |
| --- | --- |
| `guards` | `frontend/styles/guards.css`: `[hidden]`, `.sr-only` and the "Built on Gono Forum" guard. Under built-in skins (`<html data-skin-source="builtin">`) also copies of the header sizes and focus rings, which `scripts/build-styles.mjs` generates from the core stylesheets. The footer colors, from each skin's stylesheet. |
| `core` | Everything `index.css` imports. |
| `skin` | The skin's palettes, its declared header height and its stylesheet (`/skin/<id>.css`). |
| `member` | A member's personal style (`/my/style.css`), on their own pages only. |

Every declaration in `guards` is `!important`. Among important declarations the earliest layer wins, so nothing in a
later layer changes a guard, important or not; skins may not use `!important` at all, and a personal style that does
still cannot reach the guards. Among normal declarations later layers win regardless of selector specificity: a skin
overrides the core, and a personal style overrides both. The header and focus guards hold under built-in skins only,
because for imported and instance skins those rules are warnings: such a skin may change them, and pays for it if the
header navigation no longer fits.

The same goes for widths: a skin rule without a media query also beats the core's rules for narrow screens. A skin
that sets `display`, a grid, `position` or `order` for wide screens keeps it there with `@media (min-width: 761px)`
(or another breakpoint one pixel up, [styles.md](styles.md), "Breakpoints"), so the core's narrow layouts still
apply below it; `@media (min-width: 1100px)` is where the side navigation shows beside the page, and
`@media (max-width: 1099px)` where it has folded into the drawer.

## Text for screen readers only

What no look shows on screen but every page should still say carries the class `sr-only` in the templates: the
`guards` layer keeps it out of sight and in the accessibility tree, and no skin can show it. What a look decides on
is hidden from sight in the `core` layer instead, with the same declarations, so a skin may show it again: the
author's name in topic rows and the unread words ("List rows", "Unread"), and what only some widths or states leave
out (the rail header's labels, the timeline's heading once its scrubber is drawn, the docked reply box's label). A
skin shows such an element by undoing them: `position: static; inline-size: auto; block-size: auto; overflow:
visible; clip-path: none; white-space: normal`.

A skin brings no markup, so it cannot add the class to what it wants read but not seen (a label beside an icon, a
heading its layout makes needless). It writes the declarations of `.sr-only` itself, in one rule for each media query
whose selector lists every such element, and adds a line to the list for the next one:

```css
.replies-head,
.floor__edited-label {
  position: absolute;
  inline-size: 1px;
  block-size: 1px;
  padding: 0;
  overflow: hidden;
  clip-path: inset(50%);
  white-space: nowrap;
}
```

Not `display: none`, `visibility: hidden` or `content-visibility: hidden`, which take the text out of the
accessibility tree as well: a link whose label goes that way loses its name. A link or button hidden this way must show
again while it has keyboard focus (the core's skip link and notifications link do, with `:not(:focus)` and `:focus`
rules of their own); none of the built-in skins hides one. `scripts/skin-lint.mjs` holds the built-in skins to the
form: a rule with `clip-path: inset(50%)` that lacks one of the other six declarations, or a second such rule in the
same media query, is an `sr-only` finding ([skin-development.md](skin-development.md), "What a skin no longer
needs"). The checker does not look for it, so an imported or instance skin may write it any way that keeps the text
in the tree.

## The stylesheet of a skin

Every page on `layout/base.html` links the skin after `forum.css` and before a personal style:
`/skin/<id>.css?v=<hash>`, where the hash is the first 12 hex digits of the stylesheet's SHA-256, so a new version of
Gono Forum that generates other rules for the same skin also gets a new address. Where the site or the domain has seed
colors ([styles.md](styles.md), "Seed colors"), the page links the skin's colored variant instead,
`/skin/<id>.css?c=<primary><secondary>&v=<hash>` (`c` is the two seeds as twelve hex digits): the same stylesheet
with every palette derived from the seeds, and its own hash, so the address changes with the colors. It holds, in this
order:

1. `@layer guards { … }` with the footer colors of each palette;
2. `@layer skin { … }` with each palette's three rules, `--masthead-h` when the manifest declares a header height,
   and the skin's stylesheet as written.

The address is served without a session or cookies, compressed with brotli or gzip when the browser accepts it
(`Vary: Accept-Encoding`), like `/boards.css` and the static assets. With the current hash it is cached for a year: `public` for skins
a page of the site uses (the site's or a domain's choice, and `default`) and for the colored variants a page uses (the
skin and seed colors of the site or of a domain), `private` for others, so a skin being previewed stays out of shared
caches. Another hash gets the current stylesheet with `no-cache`; a `c` that is not twelve hex digits is not found.

A colored variant is only compiled for seed colors the site or a domain uses, and the process keeps those with the
skins (at most 32, the oldest dropped first), or for the administrator previewing those colors on that skin: the
request carries their sealed preview cookie, only then is their session looked up, and the variant is compiled off the
request workers, served `private` and not kept. Any other `c` compiles nothing and gets the skin's own stylesheet with
`no-cache`, so made-up addresses cost no work, and a page cached from before a color change still has a stylesheet.
`errors/plain.html` links the built-in default skin without seed colors, which needs neither settings nor the
database.

## Choosing a skin

The site's choice is the layout document `settings.layout.{body,title,updated_at}`, three rows of the settings table
read by the page frame in the same statement as the settings (see [settings-and-caching.md](settings-and-caching.md)).
Its body is JSON:

```json
{"v": 1, "skin": "ledger", "palette": "main", "based_on": {"skin": "ledger", "version": "1.2.0"}, "places": null,
 "colors": {"primary": "#0f766e", "secondary": "#f97316"}, "home": "boards"}
```

An empty body means the built-in default with its own colors. `based_on` records the skin and version the choice was
made from; `places` holds the blocks of the places the document changes ("Places and blocks"), `null` while it
changes none. `home` is what the home page opens with ("Board directory home"), left out to follow the next
layout. `colors` holds the
seed colors ([styles.md](styles.md), "Seed colors") and is left out while the skin's own colors are used; only the two
seeds are stored, and the colors are derived from them for whichever skin is in use. Each domain may have an override
document, `settings.domain_layout.<domain id>.{body,title,updated_at}`, with the same structure; keys it leaves out
come from the site's, and its `colors` may also be `"skin"`, the skin's own colors even where the site has seeds. A
request uses the domain's skin, then the site's, then `default`; a palette the skin does not have falls back to its
default palette; it uses the domain's colors unless the domain leaves them out, then the site's. Deleting a domain
deletes its document, and a domain document left with neither a skin nor colors of its own is deleted too.

Choosing is done at `/manage/skins` (the site) and on a domain's page under Multiple domains, and seed colors at
Appearance › Colors and on a domain's page; all of these lock the document's rows, check the administrator and, for an
imported skin, that its row still exists, then write the document, record `skin.select` (a skin) or `skin.colors`
(colors, with the seeds before and after) and clear the settings block. Changing skins keeps the colors. An imported
skin that a page uses cannot be deleted.

## Board colors and glyphs

An administrator can give each board a color and one of 32 built-in glyphs in the board's form (Forums › Forums):
"Give this forum a color" with a color picker, and a choice of icon. They are stored on the board row (`color`, empty
or `#rrggbb` in lower case; `glyph`, empty or a glyph name, `organization/glyphs.rs`) and checked on every save. The
default look draws them: the board badge of list rows and of the thread head is filled with the board's color and
begins with its glyph, the board tree of the side navigation and the board head draw the glyph in the board's color,
and the board directory sets it on a square in that color. A board without either keeps the neutral colors. The boards of the setup wizard's
sample content, of `gono-forum-cli seed-demo` and of the example datasets (`examples/content/`) come with both, and a
content dataset may set them ([content-import.md](content-import.md), "boards.json").

- **Variables.** While at least one board has a color or a glyph, every page links the board stylesheet
  `/boards.css?k=<skin>&v=<hash>` after `forum.css` (`<link … data-board-style>`), compiled for the page's skin
  (`k` is the hash of the skin's stylesheet, so a colored variant has its own). It sets, on the `data-board="<fid>"`
  hook of list rows, board blocks, the board head, the thread page's `article.thread`, the rows of the forum
  directory (`/forums`), a board page's banner (`div.page-hero`, "Page head banner") and the side navigation's
  new-thread button on a board's pages (`a.block-nav__post`, "Core blocks"), inside the `core` cascade layer:

  | Variable | Value |
  | --- | --- |
  | `--board-color` | The board's color, moved in lightness only as far as needed for 3:1 against the `--panel` and `--bg` of the skin's palette (with the seed colors derived into it, when the page has them), separately in light and dark mode (dark values under `[data-theme="dark"]` and in `@media (prefers-color-scheme: dark)` for the system theme). A skin with several palettes gets the values of each under `:root[data-palette="<name>"]`. |
  | `--board-on-color` | Text for `--board-color` as a fill: white or the light mode's ink, with 4.5:1. |
  | `--board-glyph` | The board's glyph as an SVG image with black strokes, for `mask-image: var(--board-glyph)`. |

  A board without a color has no `--board-color`, so a skin writes a fallback: `var(--board-color, var(--accent))`.
  The stylesheet is served without a session and kept for a year with the current hash: `public` for a skin (or
  colored variant) a page of the site uses, `private` for one only a preview shows. Any other `k` gets the built-in
  default skin's board colors with `no-cache`. The process keeps the stylesheets of up to 32 skins and compiles them
  again when the boards change. A `k` of a colored variant that a page of the site uses is answered with that
  variant's board colors even when the process holds no compiled copy of it (with caching off the skins are loaded
  again for every request): the variant is compiled the way the page frame compiles it.
- **Symbols.** Pages that draw glyphs include `partials/board_glyphs.html` once, which defines
  `#board-glyph-<name>` symbols drawn like every other icon (docs/styles.md, "Icons"); markup uses them as
  `<svg><use href="#board-glyph-<name>"></use></svg>`.

The glyph names are `chat`, `megaphone`, `question`, `lightbulb`, `bug`, `wrench`, `code`, `book`, `graduation`,
`newspaper`, `calendar`, `people`, `coffee`, `star`, `image`, `music`, `film`, `gamepad`, `palette`, `briefcase`,
`tag`, `globe`, `pin`, `archive`, `heart`, `home`, `flag`, `shield`, `leaf`, `rocket`, `trophy` and `lock`. A board's
uploaded icon image (`icon_aid`) is separate and unchanged.

## Places and blocks

A page has fixed places, and each place shows a list of blocks. A block is a data source ([data.md](data.md)) with
its parameters and a view, or one of the core blocks below. A page takes the blocks of each place, place by place,
from the first of: the domain's layout document, the site's, the skin's manifest (`[layout]`, with the `default`
skin's places it leaves out under `base = "default"`, "What a manifest leaves out"), and the core default layout, which
shows what the templates showed before layouts (`layout.rs`, `core_default`).

| Place | On | Where | Blocks | What it takes | Core default |
| --- | --- | --- | --- | --- | --- |
| `home.aside` | the home page, its later pages and search | the aside | 8 | every data source but `thread.outline` and `boards` in its `rows` view, every core block but `board-head`, `site-intro`, `nav-site` and `thread-reply` | `member-card`, hot threads, latest threads, `recent-local`, `site-overview`, `friend-links` |
| `board.aside` | board pages | the aside | 8 | as `home.aside`; `current` means the board | `member-card`, the board's hot and latest threads |
| `thread.aside` | thread pages | the aside | 6 | as `home.aside`, and `thread.outline` and `thread-reply` | `member-card` |
| `thread.foot` | thread pages | after the floors and the reply box, at the end of the main column, in `div.thread-foot` | 2 | `threads` in any view (its `table` view only here), `markdown`; a `threads` block here leaves the page's own thread out; `current` means the thread's board | empty |
| `page.head.home`, `page.head.board`, `page.head.thread` | those pages | the top of the main column (after the breadcrumb on thread pages), in `div.page-head`; a band opening the main region under a skin with `frame.page_head = "banner"` ("Page head banner") | 2 | `markdown`, `site-intro`, `site.stats` in its `compact` view; on the home page and board pages `boards` in its `rows` view; on board pages `board-head` | `board-head` on board pages, empty elsewhere |
| `footer` | the pages with places | inside the footer, before the policy links, in `div.colophon__blocks` | 4 | `markdown`, `site.links`, `site.stats` | empty |
| `side.nav` | every page but the admin area, under a skin with side navigation | the side navigation ("Side navigation") | 4 | `nav-boards`, `nav-links`, `nav-site`, `markdown` | empty |
| `site.aside` | the site's member lists: the leaderboard (`/ranks`), the friend links (`/links`), the verified members (`/verified`) and member search (`/search/users`) | the aside | 6 | as `home.aside` | `member-card`, hot threads, latest threads |
| `member.aside` | the member center (`/my` and its pages) | the aside, after the member's own card (`partials/my_card.html`, with the center's links), which always stays | 6 | as `home.aside` | hot threads, latest threads |

A page shows at most 10 blocks across its places (a layout is refused when the places of one page, `side.nav`
included, hold more); the policy links and the "Built on Gono Forum" line are always the
core's, and blocks only sit beside them. A board page whose head has no `board-head` block, and the home page, write
their heading for screen readers only. Search results keep their own head and use `home.aside`. The member lists and the
member center have no page head and no footer blocks; only their asides are places. An empty aside stays in the page
as an empty `aside.layout__aside`, which the core folds away, so the main column takes its room
(`.layout__aside:not(:has(> *))`).

### Blocks

```json
{"id": "hot-week", "source": "threads", "params": {"scope": "current", "sort": "hot", "days": 7, "limit": 10},
 "view": "mini-list", "title": {"key": "block-title-hot"}, "show": "all", "keep_on_phone": false}
```

| Field | Value |
| --- | --- |
| `id` | 1 to 32 lowercase letters, digits and hyphens, starting with a letter; unique in the document. |
| `source` | A data source with views, or a core block. |
| `params` | The source's parameters ([data.md](data.md)); `current` is the page's board or thread. Core blocks take none. |
| `view` | One of the source's views; core blocks have one and may leave it out. |
| `title` | `{"key": "block-title-…"}` (`block-title-hot`, `-latest`, `-active`, `-featured`, `-pinned`, `-boards`, `-new-members`, `-ranks`, `-honors`, `-verified`, `-moderators`, `-stats`, `-links`, `-outline`, `-notice`, `-navigation`, `-child-boards`), or `{"text": {"en": "…", …}}` by language tag, English required, at most 40 characters each. Data-source blocks and `markdown` take one, and need one in an aside; the core cards carry their own headings and take none. |
| `show` | `all` (default), `guests` or `members`. |
| `keep_on_phone` | `true` keeps the block when the aside folds away on phones (`panel--keep`). |
| `body` | `markdown` only: the text by language tag, English required, at most 4 KB each, rendered and cleaned like posts. |

Documents and skins are checked strictly when they are saved or imported: an unknown key, place, source, view or value,
too many blocks for a place or a page, a repeated id, or a block in a place that does not take it refuses the whole
layout, naming the field (`places.home.aside[2].view`). Pages read them leniently: a block that no longer passes (a
view an upgrade removed, a board that was deleted) is skipped and logged as an error, never an error page, and the
debug panel lists every block of the page with its time and the skipped ones with the reason.

### Core blocks

| Block | View | What it shows |
| --- | --- | --- |
| `member-card` | `card` | The signed-in member's card, or the sign-in card. |
| `recent-local` | `list` | The visitor's recently viewed threads, which `site.js` fills from local storage. |
| `site-overview` | `card` | The site statistics and the newest members. |
| `friend-links` | `list` | The friend links and the link to apply; only on page 1 of the main domain's home page. |
| `board-head` | `head` | A board page's head: name, icon, follow and filter controls, description, moderators, posting guide; it carries the board's `data-board`. On a board with a glyph and no uploaded icon (which shows as `img.board-head__icon`), the glyph stands before the heading as an inline `<svg>` in `span.board-head__glyph` (`aria-hidden="true"`), in the board's color ("Board colors and glyphs"). The board's counts are an optional element ("Optional elements"). |
| `nav-boards` | `tree` | The board tree with the new-thread button, which carries the `data-board` of the board it starts a thread in (the page's board, unless the reader blocked it), so the board variables reach it; the board of the page, or of the thread, is `aria-current="page"`. A heading ("Forums", `h2.block-nav__title`) stands over the tree and names the block's `<nav>` through `aria-labelledby`, and a link to the forum directory (`a.block-nav__all`, `/forums`) follows it; a link to all threads before them is an optional element ("Optional elements"). Where the `nav-site` block stands in the same side column, the core leaves the tree's own new-thread button and its link to the directory out, since that block has both. |
| `nav-links` | `list` | The header navigation's entries, as the navigation document (`/manage/navigation`) sets them. While the site has no navigation document (or one that no longer parses) and the header shows its default list of top-level boards, the block shows nothing: that list is what `nav-boards` shows, so a layout with both does not list the boards twice. |
| `markdown` | `prose` | Its `body` in the page's language. |
| `nav-site` | `list` | The site's own destinations, an icon (`svg.block-site__icon`) and a label (`span.block-site__label`) each: the new-thread entry (`a.block-site__link--compose`), the thread list, its newest threads (`/?sort=created`) and its featured threads (`/?sort=featured`), the forum directory and the leaderboard; the page's own is `aria-current="page"` (the thread list on the home page in its other sorts). For signed-in members optional entries follow ("Optional elements"): their threads (`/my/threads`) and messages (`/my/messages`), and for staff content management (`/manage`). Side navigation only; under the rail header ("Rail header") it shows the icons alone. |
| `thread-reply` | `button` | A "Reply" button that goes to the thread page's reply box (`#reply-editor`), which every thread page has. The thread page's aside only. |
| `site-intro` | `head` | The site's name and description, the words of `site` in the page data block ("Page data"): another domain's own name where it has one, and the language's default description when the site leaves it empty. The name is a paragraph, not a heading, so the page keeps its own heading. `data-hero-key` holds twelve hex digits of the SHA-256 of the name and description, the key the `hero-dismiss` module keeps when the reader closes the welcome ("Behavior modules"); under a skin with that module, a reader whose cookie holds this key does not get the block. It also holds an optional welcome and search field ("Optional elements"). Page heads only. |

### Views

Each view is an Askama template, `templates/blocks/<source>/<view>.html`; the member sources share
`templates/blocks/members/<view>.html`, which their own templates include.

| Source | Views |
| --- | --- |
| `threads` | `mini-list` (titles; hot threads with their reply counts), `list` (with board, time and replies), `cards` (with the first thumbnail), `table` (the thread list's columns under their heads: each title over its board badge, then replies, views and the last activity; as wide as the column, so only in `thread.foot`; from 760px down without the views) |
| `boards` | `tree`, `grid`, `directory` (with description, counts and the latest thread), `rows` (the board directory's rows, `partials/board_dir_item.html`, in a `section.board-dir` headed by the block's title: the boards with their glyphs, descriptions, child boards, counts and latest threads as `counts` and `last_post` ask; page heads of the home page and board pages only, and left out while it has no board). With `parent: "current"` on a board page it lists the board's child boards, and shows nothing on a child board's page. |
| `members.recent`, `members.honors`, `members.verified`, `moderators` | `avatars`, `list` |
| `members.rank` | `avatars`, `list`, `table` |
| `site.stats` | `figures`, `compact` |
| `site.links` | `links` |
| `thread.outline` | `timeline` (the pages, each with the date it begins; the `timeline` module draws a scrubber over them), `progress` (the pages with their floors; the `progress` module adds the floor being read) |

Every block's outer element carries `block block--<source> block--<view>` among its classes (the dot of a source name
written as a hyphen, `block--site-stats`) and `data-block="<id>"`. Rows and tiles of threads and boards carry
`data-board`, so the board variables ("Board colors and glyphs") reach them, and so does the board head. The core
default layout renders the same markup the templates wrote before layouts plus these hooks (and the board head's
`data-board`) and the `div.page-head` around a board head;
`tests/default_layout_http.rs` compares it with HTML recorded from the old templates.

## Frame

The skin's manifest and the request's choice are written on `<html>`:

| Attribute | Value |
| --- | --- |
| `data-skin` | The skin's id. |
| `data-skin-source` | `builtin`, `imported` or `instance`. |
| `data-palette` | The palette in use. |
| `data-nav` | `side` when the page shows the side navigation ("Side navigation"), else `top`. |
| `data-header-boards` | `true` when the header shows its board navigation: always beside the top navigation, and beside the side navigation unless the skin sets `frame.header_boards = false`. |
| `data-header` | `compact` when the page shows the compact header ("Compact header"), `rail` when it shows the rail header ("Rail header"); absent for the standard one. |
| `data-avatar-shape` | `circle` or `square` when the skin fixes that shape; when it leaves the shape to members, `circle` for a member who chose round avatars. Absent for the default rounded corners. |
| `data-behaviors` | The behavior modules the page loads, space-separated ("Behavior modules"); absent when it loads none. |
| `data-rail-expanded` | Under the rail header of a skin that turns on the `rail-expand` module, while the reader keeps the start rail wide (the module's cookie, "Behavior modules"); also on pages that load no modules, so the rail keeps its width there. |
| `data-side-folded` | On a thread page with side navigation under a skin with `frame.thread_side_nav = false`: the page has no side column and the header's drawer holds the navigation at every width ("Side navigation"). |
| `data-phone-header` | `title` under a skin with `frame.phone_header = "title"` ("Phone header"); absent otherwise. |
| `data-side-foot` | On a page that shows the side column under a skin with `frame.side_foot = true` ("Side navigation"); absent otherwise. |

Three options change single elements rather than the frame:

- **`thread_actions_foot = true`** moves the thread's tools (the Reply shortcut `a.thread-head__reply`, the
  follow control and, for moderators, "Move thread") from the thread head's `div.thread-stats__tools` to
  `div.thread-actions` (`role="group"`, named "Thread tools") after the replies section and before the thread foot, as
  Discourse puts its topic footer buttons. Both holders also carry the class `thread-tools`, where the `share` module
  adds its button.
- **`like_heart = true`** draws the like control's icon (`svg.actions-bar__icon`, also in the top replies) as a heart
  (`data-like-icon="heart"`) instead of a raised thumb.
- **`side_foot = true`**: see "Side navigation".

### Side navigation

A skin with `frame.nav = "side"` moves the navigation into a column at the start of the page, beside the main region,
under the full-width header. The column shows the blocks of the `side.nav` place ("Places and blocks"), so the skin's
`[layout]` must give it at least one (or, under `base = "default"`, inherit the `default` skin's); `nav-boards`,
`nav-links` and `markdown` take no data beyond the page frame, so the column appears on every page built on
`layout/base.html` except the admin area (which keeps its module menu):

```html
<div class="site-frame container">
  <div class="side-nav" data-side-nav>…the side.nav blocks…</div>
<main class="site-main site-frame__main" id="main" tabindex="-1">…</main>
</div>
```

- **Header.** The header stays at the top across the whole width. With `frame.header_boards = false` it leaves out its
  board navigation (`.masthead__boards`), and may take the compact layout ("Compact header"); otherwise it keeps it,
  and `router/nav_fit.rs` leaves room for the drawer toggle in the width tiers below 1100px. The `side-nav-toggle`
  module ("Behavior modules") lets the reader hide the column on wide screens.
- **Narrow screens.** From 1099px down the column folds away and the header's drawer button shows, as it does from
  900px down under the top navigation; the drawer (a `<details>` element, so it opens without JavaScript) lists the
  boards as before. `site.js` treats the drawer as the navigation up to that width.
- **Sticking.** The column sticks under the header (`inset-block-start: var(--sticky-top)`) and scrolls on its own when
  it is taller than the window; `navigation.js` keeps its scroll position across boosted navigation.
- **Falling back.** A page whose `side.nav` has no block for this visitor (an administrator's layout that empties the
  place, only blocks with `show: "members"` for an anonymous visitor, or only a `nav-links` block while the site has
  no navigation document; see "Core blocks") shows the top navigation with the header's boards, as does the admin
  area. `data-nav` says which the page shows.
- **Width.** `--side-nav-w` (200px) is the column's width; a built-in skin keeps it.
- **Thread pages.** A skin with `frame.thread_side_nav = false` leaves the column out of thread pages, so the thread
  and its aside take the page width. Those pages keep `data-nav="side"` and the header without its boards, carry
  `<html data-side-folded>`, and show the drawer toggle at every width; the drawer lists the boards as it does on
  narrow screens, and `site.js` treats it as the navigation (making the rest of the page inert while it is open).
  The option needs side navigation without the header's boards, which `router/nav_fit.rs` fitted with the toggle only
  below 1100px, and is refused with the rail header, whose start rail is the side navigation.
- **The column's foot.** A skin with `frame.side_foot = true` ends the column with `div.side-foot`, as Discourse's
  sidebar ends with its footer: a "More" menu (`details.side-more`, its toggle `summary.side-more__toggle`) holding the
  footer's links (`ul.side-more__list`, named like the footer's list) and `div.side-foot__tools` with the theme switch
  (`button.theme-switch.side-foot__theme`, which `site.js` handles like the header's); the `shortcuts` module adds its
  keyboard button there. From 1100px up, while the column shows, the column takes the window's height with the foot
  at its bottom (kept in view when the column scrolls), the footer leaves out its link list and the header its theme
  switch; below, where the column folds away, both keep theirs. The "Built on Gono Forum" line stays in the footer
  ("Built on Gono Forum"). `<html data-side-foot>` is set on the pages that show the foot. The option is refused
  without side navigation and with the rail header, whose rail has no room for words.

### Compact header

A skin with `frame.header = "compact"` gives the header a quieter row: the brand at the start, the tools at the end,
and the search as a button among them instead of the search box. The manifest may only choose it together with
`frame.nav = "side"` and `frame.header_boards = false`, so the header has no board navigation for `router/nav_fit.rs`
to fit; a page that falls back to the top navigation ("Falling back", the admin area) keeps the standard header.

- **Search.** `details.masthead__find` with `summary.masthead__find-toggle` (named "Search threads" for screen
  readers) and `div.masthead__find-panel`, which holds the usual search form (`form.masthead__search`) at full width
  and hangs under the header at the end side. It opens without JavaScript; `site.js` puts the cursor in the field when
  it opens and closes it on Escape or a click outside, like "More". For visitors it comes last, after the buttons; for
  members before the notifications link and the account menu.
- **Guest buttons.** Sign-up (`masthead__action--register`) comes before log-in; from 760px down sign-up moves into
  the drawer as before.
- `<html data-header="compact">` marks the pages that show it. The header sizes keep their guards; the core rules of
  the compact header key on the search button, not on the attribute.

### Rail header

A skin with `frame.header = "rail"` has no bar across the top of wide screens. The manifest may only choose it
together with `frame.nav = "side"` and `frame.header_boards = false`, like the compact header, whose markup it is:
`<header class="masthead masthead--rail">`, and `<html data-header="rail">` on the pages that show it.

- **Wide screens (1100px and up).** The header does not stick: its row keeps the brand at the top of the page. Its
  tools (theme switch, search button, notifications and the account menu, or the guests' buttons) stand in a rail at
  the end edge of the window, and the side navigation in a rail at the start edge, both 56px wide (`--rail-w`) and
  as high as the window; the page sits between them. What opens from the end rail (the search panel, the account
  menu) opens beside it. `--masthead-h` is 0, so sticky asides and anchor targets take the safe area alone, and the
  `autohide-header` module has nothing to hide.
- **The start rail** shows the `nav-site` block ("Core blocks") as icons, each named by its label for screen readers
  and as a tooltip. Its width is `--rail-start-w`, the end rail's (`--rail-w`) unless the `rail-expand` module
  ("Behavior modules") widens it to show the names; the page and the fixed parts beside it follow. A rail has room for nothing else: a page whose `side.nav` holds any other block (a layout that
  adds the board tree, say) shows the ordinary side column under the compact header instead. A skin that chooses the
  rail puts `nav-site` alone into `side.nav`.
- **Guests' buttons** carry an icon each (`svg.masthead__action-icon`, the words in `span.masthead__action-label`);
  the rail shows the icons and keeps the words for screen readers.
- **From 1099px down**, where the side navigation folds into the drawer, the header is the compact header: a bar
  across the top with the drawer button, the brand and the tools.
- **Phones (760px and down).** Nothing sticks at the top here either. The brand heads the page, and the drawer
  button and the tools stand in a bar at the bottom edge of the window, the button at the start and the tools at the
  end, the guests' sign-up and log-in buttons as their icons; what opens from the bar opens upward, and the docked
  reply box and the page-jump buttons sit above it.
- A page that falls back to the top navigation ("Falling back", the admin area) keeps the standard header.

The fixed parts of a page keep clear of the rails and of the bottom bar: the reading bar, the docked reply box and
the page-jump buttons.

### Page head banner

With `frame.page_head = "banner"` the blocks of a page's `page.head.*` place leave the main column and open the main
region as a band in the hero colors, `--hero-bg` and `--hero-text` (by default the core scheme's `--panel-alt` and
`--text-strong`; checked like text, 4.5:1). Under the top navigation the band spans the whole page width and its
content keeps the page width; beside side navigation it spans the main column:

```html
<main class="site-main site-main--hero" id="main" tabindex="-1">
<div class="page-hero"><div class="page-hero__inner container"><div class="page-head page-head--banner">…</div></div></div>
<div class="container">…the page…</div>
</main>
```

Inside the band the text roles (`--text-strong`, `--text`, `--text-muted`, `--link`) take the hero's text color and
the blocks lose their card look. A page without head blocks (by default every page but board pages) has no band, and
its markup is the same as under `column`. The band stays inside `<main>`, so the skip link and the page's heading
work as before. On a board page the band carries the board's `data-board`, so the board variables reach it ("Board
colors and glyphs").

With `frame.page_head = "wide"` the band also spans the side column beside side navigation (under the top navigation
it is the same as `banner`): the frame's grid gets a first row for the band, `<main>` spans both rows as a subgrid,
and the page's content is wrapped for the second row:

```html
<div class="site-frame container site-frame--wide">
  <div class="side-nav" data-side-nav>…</div>
<main class="site-main site-frame__main site-main--hero" id="main" tabindex="-1">
<div class="page-hero"><div class="page-hero__inner"><div class="page-head page-head--banner">…</div></div></div>
<div class="site-frame__content">…the page…</div>
</main>
</div>
```

The markup keeps its order, so the side navigation still comes before `<main>` for the keyboard while the band shows
above it. The band's ground reaches the window's edges as a box shadow clipped to its height (`--hero-bg`; a skin
that paints the band in another color paints the shadow too), which takes no room and adds no scrolling. From 1099px
down, where the side column folds into the drawer, the band opens the main region as before, still edge to edge.

Under `banner` and `wide` a member's space puts the member's head (`section.profile__head`, with the name as the
page's heading) at the top of the band instead of the main column, after the page head's blocks if a layout gives the
page any: the page writes it into `{% block band %}` of `layout/base.html`. The band then has the head's card look
removed like any block in it (`.page-head--banner > .panel`).

### Phone header

With `frame.phone_header = "title"`, from 760px down the header shows a back button (`a.masthead__back`, "Back": a
thread page to its board, a child board to its parent board, a top-level board and every other page to the home page;
the home page's list has none) and the page's title in place of the brand
(`p.masthead__title`, `aria-hidden`, since the page's own heading names it; on the home page's list "All threads"),
the search as the compact header's button and panel (`details.masthead__find`, a second copy of the search form
beside the box, outside `.masthead__tools`), and a new-thread button at the end (`a.masthead__compose`), and leaves
the visitor's sign-in buttons to the drawer, which lists them. Wider, the header is the standard one; under the
compact or rail header the search is already a button and is not copied.

### Board directory home

Page 1 of the home page's bare address (`/`, without another sort or a category) can open with the board directory
above the thread list: each top-level board the visitor sees, with its uploaded icon or its glyph, its name and
description, its child boards, its thread count and posts today (and its posts in all, an optional element), and its newest thread by last activity with the last
poster's avatar and the time. The thread list and its paging follow as before, so `/page-N` is still the thread list.
The records are the `boards` data source's with `counts` and `last_post` ([data.md](data.md)), read as the visitor
like every list; a board the anonymous statistics do not count shows no counts, and a latest thread whose poster the
visitor blocked is left out.

What the home page opens with comes from the first that chooses it: the administrator's previewed draft, the domain's
layout document, the site's (`"home": "threads"` or `"boards"`), then the skin's `frame.home`; `threads` when none
does. The administrator chooses it on the layout page ("Editing a layout").

```html
<section class="panel board-dir" aria-labelledby="board-dir-title" data-board-directory>
  <h2 class="board-dir__title" id="board-dir-title">Forums</h2>
  <ul class="board-dir__list">
    <li class="board-dir__item" data-board="3">
      <div class="board-dir__board"><span class="board-dir__icon">…</span><div class="board-dir__text">
        <h3 class="board-dir__name"><a href="/daily">Daily</a></h3><p class="board-dir__desc">…</p>
        <ul class="board-dir__children">…</ul></div></div>
      <p class="board-dir__counts"><span class="row-meta__threads">…</span><span class="row-meta__today">…</span></p>
      <div class="board-dir__last">…<a class="board-dir__last-title" href="/posts/77">…</a>…<time …>…</time></div>
    </li>
  </ul>
</section>
```

The rows carry `data-board`, so the board variables ("Board colors and glyphs") reach them: the glyph and the rule
before the latest thread take `--board-color`. The counts are split into number and word ("Counts").

When the skin fixes the avatar shape, a member's reading settings say so; their own choice is kept and applies again
under a skin that leaves the shape to them.

A boosted navigation (`hx-boost`) replaces the body and merges the head but keeps `<html>`; `site.js` copies these
attributes from the new page in the same step as the new skin stylesheet arrives, so moving between pages with
different skins (`/manage/skins` always uses the default) never pairs one skin's stylesheet with another's palette.

## Behavior modules

Behavior modules are scripts compiled into the binary (`static/js/behaviors/<name>.js`) that a skin turns on in its
manifest, `[behaviors] enabled` (left out, none; under `base = "default"`, the `default` skin's, "What a manifest leaves
out"); skins bring no scripts of their own, and the administrator chooses modules only by
choosing the skin. Each one only enhances the page: without JavaScript, or under a skin that does not enable it, the
page is complete and works as before.

- **Loading.** A page loads the skin's modules as deferred scripts after `site.js`, with `data-behavior="<name>"`, and
  lists them in `<html data-behaviors>`. The admin area, sign-in, sign-up, two-step verification, password and email
  pages, account security, and the other pages a personal style stays off load none (`custom_style::applies`).
- **Starting.** Each module registers once with `window.gonofModule(name, { start, after })` from `site.js` and gets
  `{ enabled(), options() }` back (`null` when its script runs a second time, which it then ends at).
  `start(scope, { reason, options })` runs only while the page loads the module: with the document once the page is
  ready (`reason` `ready`, at once for a module a boosted navigation brought later), and a microtask after every
  `gonof:swap` ("Script events") with each element the swap brought into the page (`reason` `swap`; the document after
  a boosted navigation; parts inside another part of the same swap left out). Modules start in the order of the
  skin's `[behaviors] enabled`, except that each comes after the modules its `after` names (`post-menu` after
  `post-tools-menu`, `short-dates` after `timeline`), and an error in one is logged without stopping the others. What
  a module must undo on a page that does not load it (a boosted navigation to another skin) it does in a `gonof:swap`
  listener of its own.
- **Options.** A skin gives a module options in `[behaviors.options.<name>]`, only for modules it turns on and only
  those the module takes (`skins::manifest::BEHAVIOR_OPTIONS`), each a word from a fixed list; unknown options and
  values are errors. A page that loads the module writes them into `<meta name="gonof-behavior-options">` as JSON
  (`{"docked-composer":{"preview":"wide"}}`), and `start` gets the module's own as `options`. Today
  `docked-composer` takes `preview` (below). A choice that should follow the width of the window can still be a custom
  property the skin sets in a media query, which the module reads with `getComputedStyle`.
- **Data.** Modules read the page data block ("Page data") and, where they need more, `/data/v1`, and read the header
  height from `--sticky-top` (`window.gonofStickyTop()`).
- **Access.** Every control a module adds is reachable by keyboard and named for screen readers, and scrolling and
  movement follow `prefers-reduced-motion` (`site.css` switches transitions and animations off).
- **Markup.** What a module adds is listed below; `behaviors.css` styles it, and none of it is in the server's HTML.
  A block a module has enhanced carries `data-enhanced="<name>"`. `behaviors.css` is in the `core` layer, so a
  skin's rule on the same element wins ("Cascade layers"): a module hides what it must hide with the `hidden`
  attribute, which the `guards` layer keeps hidden, and restyles a block a skin may style by moving it into an
  element of its own (as `floor-position` does).

#### `timeline`

Turns each `thread.outline` block in its `timeline` view into a scrubber: a vertical slider (`div.timeline`, the handle
`.timeline__handle` with `role="slider"`) over every floor of the thread, between links to the first and last floor with
their dates; each link holds its name before the date (`span.timeline__end-label`, "Original post" and "Now"), which
`behaviors.css` hides so the link reads as its date, until a skin shows it.

It follows the floor being read, and dragging it (the handle keeps the point where it was taken; pressing it without
moving goes nowhere) or moving it with the keyboard (arrows by one floor, Page Up and Page Down by a page, Home and End)
previews a floor with its date (`span.timeline__date`, which carries the instant it names in `data-at`); letting go or
Enter goes there, on this page by scrolling, else on its page of the flat view; Escape goes back.

A block of another thread than the page's (`tid` set to an id) does not follow the reading, and always opens that
thread's page. A reply posted with HTMX raises the slider's end of a block of the page's thread to the replies section's
`data-last-position`, the thread's highest floor. The block's page list stays in the markup, hidden on screen, and its
heading is kept for screen readers alone, since the scrubber says what it is. The block sticks under the header beside
the floors; in an aside headed by the `thread-reply` block the aside sticks as a whole.

Data: the block's outline record, the page's floors and `#topic-replies[data-last-position]`.

A block's reply shortcut (`a.block-outline__reply`, "Optional elements") stays under the scrubber.

#### `autohide-header`

The sticky header slides up while the reader scrolls down past twice its height and comes back as soon as they scroll
up. While it is away `<html data-header-hidden>` is set and `--sticky-top` drops to the safe area, so sticky asides, the
side navigation, anchor targets and the scripts that read the header height follow ("Sticky header"). It does not hide
while focus or an open menu (`details`) is in the header, and focus moving into it brings it back.

#### `docked-composer`

On thread pages where the reader can reply, the reply box (`#reply-editor`, `data-composer-box="reply"`) docks at the
bottom of the window; `<html data-composer-dock>` is `open` or `closed`. The box keeps its place in the markup, so the
editor and its forms work as before.

- While it is closed a bar (`div.composer-dock`) holds a button (`aria-expanded`, `aria-controls`) that opens it;
- while it is open the bar is hidden and the box begins with a grip (`div.composer-dock__grip`, `role="separator"`),
  which drags or, with the arrow keys, sizes the text field (`--composer-field` on `<html>`, kept in the browser), and a
  head (`div.composer-dock__head`, which stays in view while the box scrolls): the box's title, what the reply answers
  (`span.composer-dock__target`: the thread's title, or "@name #4" for a floor's Reply) and two buttons,
  `button.composer-dock__full` (`aria-pressed`; `<html data-composer-full>`: the box takes the window's height under the
  header) and `button.composer-dock__collapse`, which closes it.

A Cancel button (`button.composer-dock__cancel`) follows the form's buttons: it closes the box and, while the box holds
words, first asks whether to discard them.

Opening the box the first time turns the editor's live preview on, for a skin that lays the preview beside the field,
as its option `preview` says (`[behaviors.options.docked-composer]`): `on` always, `wide` on screens wider than 900px
(Ledger), `off` never. Without the option it does so where the skin sets `--composer-preview: beside` on the box.

Opening focuses the text field; Escape in the box closes it, except an Escape the editor used to close its emoji or
mention menu or to leave full screen, which it marks handled (`preventDefault()`). Links to `#reply-editor` on the page
open it, a page opened at `#reply-editor` or with a reply or quote under way starts with it open, and a published reply
(`composer:published`) closes it. Locked threads and visitors who cannot reply keep the inline notice.

Closing gives the focus to the bar's button where the skin shows it, else to what opened the box, else to `#main`; a
skin may hide the bar while the box is closed (Ledger does, so the Reply buttons alone open it), and
`<html data-composer-draft>` is set while the box holds words, so such a skin can keep the bar for an unfinished reply.

On pages without a reply box the new-thread links (`a[data-compose-entry]`) open the new-thread page's form in a box
docked the same way (`section#thread-editor`, `data-composer-box="thread"`), the editor script loaded for it where the
page has none, as Discourse writes a new topic over the page it was started from; the form posts as on its own page (a
published thread opens, a failed one takes the page with the message). A skin selects the box by
`[data-composer-box="thread"]` and the form's fields by their classes, not by their ids: the title is
`div.field.editor__title` and the board `div.field.editor__board`, each a label (`.field__label`) and its control, on
the new-thread page and in the box alike (an edit of the opening post has the title only). Where the new-thread page cannot be read (a
visitor sent to log in), the link is followed.

#### `side-nav-toggle`

Beside side navigation without the header's boards (`data-nav="side"`, `data-header-boards="false"`), a button at the
start of the header (`button.side-nav-toggle`, `aria-expanded`, named "Hide the side navigation" or "Show the side
navigation") that hides and shows the side navigation column from 1100px up; while it is hidden
`<html data-side-nav-hidden>` is set and the page takes the whole width. The choice is kept in this browser
(`localStorage` `gonof:side-nav`) and followed by the site's other tabs. From 1099px down the column folds into the
drawer and the button is hidden.

Data: none.

#### `post-tools-menu`

On thread pages, folds each post's tools (edit, moderate, report, withdraw) into a menu. The server writes them in a
disclosure, `details.mod-tools__more`, open and with its toggle hidden ("Optional elements"), so that without the module
they are the row of links.

The module closes each one and marks it `data-enhanced="post-tools-menu"`; `behaviors.css` then shows the toggle
(`summary.mod-tools__toggle`, named "Post tools") as an icon button and hangs the links (`div.mod-tools__items`) under
it at the end side, the withdraw confirmation inside the menu. One menu is open at a time; a click outside or Escape
closes it, and Escape returns the focus to the toggle. Replies posted with HTMX are folded as they arrive.

Data: none.

#### `rail-expand`

Under the rail header ("Rail header"), a button at the foot of the start rail (`button.rail-expand`, `aria-expanded`,
named "Show the names" or "Hide the names") that widens the rail to 200px with each destination's name beside its icon,
and back; while it is wide `<html data-rail-expanded>` is set and `--rail-start-w` is 200px, so the page moves over.

The choice is kept in a cookie of this browser (its name in `<meta name="gonof-rail-cookie">`, the value `wide`), so the
server writes `data-rail-expanded` itself ("Frame"): every page opens at the width the reader chose, those that load no
modules too, and nothing moves once the page has loaded. The site's other tabs follow a change through `localStorage`
(`gonof:rail`). From 1099px down the side navigation folds into the drawer and the button goes with it.

Data: none.

#### `online-status`

On thread pages, a dot on the avatar of each post: the floor's `span.row-avatar` gets `data-online` where its author is
online, which `behaviors.css` draws in `--success`, and `data-offline` where not, a grey dot (`--text-subtle`); a post
whose author's account is deleted gets none, and none is drawn until the answer arrives.

The module asks `GET /api/presence?uids=…` about the page's authors (their ids from the author links, at most 50 a
request), which answers `{"online": [uid, …]}` for those active within the last 15 minutes whose personal space the
visitor may see, as the profile page shows their presence, with active, unfrozen accounts; like every page, the answer
is private and not stored. Floors added later (a reply posted in place, the next page of `infinite-scroll`) are asked
about as they arrive.

Data: the author links.

#### `infinite-scroll`

On thread lists (the home page, board pages and search) and thread pages, the next page's rows or floors are added under
the current ones as the reader nears the page links, up to the last page; the page links stay, updated to the furthest
page added.

The pages are fetched as HTMX requests, so a thread page fetched this way is not counted as a view, and added with
`htmx.swap`, which fires `htmx:afterSettle` (and `gonof:swap` with the list as its target), so unread marks, the
timeline and the other modules reach the new rows. A page that fails to load leaves the page links as they are. The
address stays the first page's: going back to the list from a thread opens that page again.

Data: the page links.

A list's last page brings its end (the optional `p.list-end`) along.

#### `list-menus`

On thread lists, the toolbar's sort tabs and category tabs (each `nav.tabs` in `.list-toolbar__filters`) fold into two
menus: each becomes `details.list-menu` (`data-enhanced="list-menus"`) whose toggle (`summary.list-menu__toggle`) shows
the chosen item, or the menu's name while none is chosen, and is named by both ("Sort threads: Newest replies"); the
links hang under it (`.list-menu__items`) and load the page as before. One menu is open at a time; a click outside or
Escape closes it, and Escape returns the focus to its toggle.

Data: none.

#### `inline-replies`

In a thread's flat view, `a.floor__replies` under a reply with nested replies ("Thread pages") opens
them under the reply instead of leaving the page (`aria-expanded`, "Show replies" or "Hide replies"), in
`div.floor__inline-replies` after the link.

They come from the reply's place in the nested view, fetched as an HTMX request (so it is not counted as a view) and
added with `htmx.swap`, so the other modules reach them; their elements lose their ids, which the flat view's own floors
keep. The nested view's page links for a long list come along and lead there. A page that fails to load opens the nested
view.

Data: the link's address.

#### `progress`

On thread pages, a thin bar under the header (`div.reading-progress`, hidden from screen readers) that fills as the
reader moves through the thread; in each `thread.outline` block of the page's thread in its `progress` view, the floor
being read out of all of them (`p.outline-progress` with a `<progress>` element) and the page that holds it marked
`aria-current="page"` in the list. Blocks of another thread keep their page list.

Data: the page's floors, and an outline record of the page's thread for its last floor (else the reply count); after a
reply posted with HTMX, the replies section's `data-last-position`.

#### `hero-dismiss`

On a welcome (the `site-intro` block, "Core blocks"), a close button (`button.hero-dismiss`, named "Close the welcome";
the block gets `data-enhanced="hero-dismiss"`). Closing keeps the welcome's `data-hero-key` in a cookie this browser
sends (`gonof_hero`, with the frame's cookie suffix; its name in `<meta name="gonof-hero-cookie">`, written on pages
that load the module), removes the welcome, and the band with it when nothing else is in it, and moves the focus to
`#main`.

While the cookie holds the welcome's key the server leaves the block out (the block is skipped as empty), so later pages
open without it; a welcome with other words has another key and shows again. A preference of this browser, not of the
account.

#### `share`

On thread pages, a Share button (`div.share` with `button.share__button` and a status line `p.share__status`,
`role="status"`) after the Reply button of the `thread-reply` block, or among the thread head's tools
(`.thread-stats__tools`) where the page has no such block.

It hands the thread's title and canonical address to the system's share sheet where the browser has one
(`navigator.share`); otherwise it copies the address and says so in the status line, or shows the address to copy by
hand where copying is refused. The line clears after six seconds. Among the thread's tools it goes into
`div.thread-tools`: the head's, or the one after the floors under `frame.thread_actions_foot` ("Frame").

#### `likers`

For signed-in members, on thread pages, a line over the actions of each post with likes (`p.floor__likers`, before the
floor's own `.actions-bar`) that names up to three of the latest likers, each a link to their space, and counts the rest
("Ann, Bo, and 4 others liked this", joined by `Intl.ListFormat` in the page's language), or gives the count alone where
none can be named.

It asks `/api/likers?pids=…` about the page's posts with likes (their ids from the like controls, `#reaction-<pid>`, at
most 50 a request; 401 for visitors): `{"likers": {"<pid>": {"total", "names": [{"name", "href"}]}}}` for the live posts
of threads the member may read, naming only likers with an active account whose space the member may see and whom they
have not blocked ([queries.md](queries.md), "Last online").

After a like or an unlike the post is asked about again, and floors added later are asked about too. Visitors see the
counts alone.

#### `repliers`

On thread pages, a line over the actions of each post others replied to (`p.floor__repliers`, before the likers' line or
the floor's own `.actions-bar`) that names up to three of the latest repliers, each a link to their reply
(`/posts/<pid>`), and counts the rest ("Ann, Bo, and 4 others replied to this", joined by `Intl.ListFormat`).

It asks `/api/repliers?pids=…` about the page's posts (their ids from the like controls; at most 50 a request, in
several requests where the page has more): `{"repliers": {"<pid>": {"total", "names": [{"name", "href"}]}}}` for the
live posts of threads the visitor may read, counting each member with a live reply (`reply_to_pid`) once and naming only
active accounts, without those a signed-in member has blocked ([queries.md](queries.md), "Last online").

Visitors ask too: the replies are on the thread's pages for them. The page's posts are asked about again whenever floors
are added.

#### `search-suggest`

Turns each search field of the header (`input.masthead__query`) into a combobox (`role="combobox"`, `aria-expanded`,
`aria-controls`, `aria-activedescendant`) over a listbox under it (`ul.search-suggest`, `role="listbox"`, named "Search
suggestions"): as the reader types two characters or more, after a pause, it lists the threads
(`li.search-suggest__option--thread`) and members (`--member`) `/api/suggest?q=…` returns under their group headings
(`li.search-suggest__group`), and last an entry that runs the full search (`--all`).

Up and Down choose an option (`aria-selected`), Enter opens it, or submits the search when none is chosen, Escape and
leaving the field close the menu.

`/api/suggest` answers `{"threads": [{"title", "href"}], "members": [{"name", "href"}], "all"}` with the first five
threads of `/search` for the words (page 1, the same scope, blocks and cache) and the first five members of
`/search/users`; shorter words read nothing.

#### `notification-menu`

For signed-in members, a bell button among the header's tools (`button.notification-menu__toggle`, `aria-expanded`,
named like the header's notifications link, the unread count as `span.notification-menu__count`) that opens a panel
under it (`div.notification-menu`) with the notification list of `/my/notifications` (`#notification-list`, fetched as
an HTMX request and added with `htmx.swap`, so its buttons work as on that page and update the header's link and dot out
of band) and a link to the page at its foot.

The header's link, which the bell stands in for, gets `hidden` while the bell is there. Escape or a click outside closes
the panel, Escape returning the focus to the bell. On the notifications page itself, and from 760px down (where the
drawer lists the page), there is no bell.

#### `side-sections`

In the side navigation, the board tree's heading (`h2.block-nav__title`, where the skin shows it) holds a button
(`button.side-section__toggle`, `aria-expanded`, `aria-controls` the tree, a chevron and the heading's words) that folds
the tree and the link to the forum directory away and back: they get `hidden`, which no skin can show, and the block
`data-folded`, which turns the chevron.

The ids of the folded blocks are kept in a cookie of this browser (its name in `<meta name="gonof-side-cookie">`, the
ids joined by dots), so the server writes `data-folded` and `hidden` itself and nothing moves once a page has loaded; a
page that does not load the module ignores the cookie. Another tab of the site follows at once.

#### `header-title`

On thread pages, once the thread's title has gone up under the sticky header, the header shows it after the brand
(`div.header-title`): a link back up to the title (`a.header-title__link`, which scrolls to the top and moves the focus
to the title) and the thread's board badge (`span.header-title__board` holding a copy of the head's `a.board-chip`, with
the thread's `data-board`, so it has the board variables).

`<html data-header-title>` is set while it shows; from 640px down the badge is left out and the title takes the brand's
place. A skin that turns it on usually leaves `autohide-header` off, since a header that slides away cannot show the
title.

#### `quote-selection`

On thread pages whose reply box holds the editor, selecting text inside the body of one post that has a Quote action
shows a Quote button by the end of the selection (`button.quote-selection`, after the post's `div.prose`, so the
keyboard reaches it after the text).

It inserts the selection into the reply box at the cursor as Markdown: the post reference Quote writes
(`[Quote](post:<pid>)`, the pid read from the floor's Quote link), each line of the selection after `> `, and an empty
line, at most 2,000 characters of it; then it opens the reply box (a link to `#reply-editor`, which `docked-composer`
opens in place) and puts the cursor after the quote. The button leaves with the selection and on Escape.

#### `shortcuts`

Keyboard shortcuts:

- on a thread list `j` and `k` select the next and previous thread (the row gets `data-shortcut-selected`, a bar in the
  accent along its start edge, and comes into view) and `o` or Enter opens it;
- on a thread page `j` and `k` move between the floors the same way and `r` opens the reply box;
- everywhere `/` opens the search (the header's search box, or the compact header's search panel), `g` then `h` goes to
  the home page, `g` then `c` to the forum directory, and `?` opens a dialog (`dialog.shortcuts-help`, a list of the
  keys with a Close button) that lists them.

Keys typed into a field, with Ctrl, Alt or Meta, or while a dialog or a menu (`details[open]`) is open do nothing.

Under a skin with the side column's foot (`frame.side_foot`, "Side navigation") it also adds a keyboard button there
(`button.side-foot__shortcuts`, named "Keyboard shortcuts") that opens the dialog.

#### `new-threads`

On the first page of a thread list (the home page and board pages, not search), the list's first page is fetched again
every minute while the page is in view, as an HTMX request like `infinite-scroll`'s pages.

When it holds threads the page does not show, or whose last activity (`time.row-meta__time`) is newer than the page
shows, a button above the list (`button.new-threads__button` in `div.new-threads`, a `role="status"` region) says how
many ("3 new or updated threads. Show them") and loads the list again as a boosted navigation. Pinned rows are not
counted. When the page comes back into view after a minute or more it checks at once; a fetch that fails changes
nothing.

#### `floor-position`

On thread pages with a `thread.outline` block, from 760px down: a button floating at the bottom of the window
(`button.floor-position`, over the reply dock where there is one) showing the floor being read out of the thread's
highest (`3 / 11`, read as the timeline reads it, and named by that text and "show the timeline").

Pressing it moves the outline block into a sheet along the bottom (`div.floor-position__sheet`, `aria-controls` of the
button, which no skin styles) and sets `<html data-floor-position-open>`; pressing it again, Escape, a click outside the
sheet or following a link in it puts the block back.

#### `like-count`

For signed-in members, on thread pages, a post's likes become a button of their own before its like control
(`button.like-count`, `aria-expanded`, named "4 likes, show who liked this"), as Discourse has them; the like control
keeps its icon and its own count gets `hidden`.

Pressing the count shows who liked the post in a line over its actions, the `likers` module's line (`p.floor__likers`,
`id="likers-<pid>"`), and pressing it again hides it; the names come from `/api/likers` (as for `likers`) when the line
first opens. After a like or an unlike the post's button is drawn again, and an open line asks again.

Posts without likes have no button; visitors keep the counts in the like controls. A skin turns on this module or
`likers`, not both.

#### `user-card`

On thread pages, pressing a member's name in a floor's head (`a.row-author`), the floor's avatar beside it, a name in
the thread summary's people or in a likers line opens a card over the page (`div.user-card`, a non-modal `role="dialog"`
named by the member's name, `data-uid`) instead of leaving it, as Discourse's user card.

The card holds the member's head from their space (`section.profile__head[data-profile-head]` of `/space/<uid>`, fetched
as an HTMX request and added with `htmx.swap`, its heading turned into a paragraph), whose buttons work as there
(message, follow, block, report), and a link to the space (`a.user-card__space`).

Escape, a click outside or following a link closes it, and Escape gives the focus back to the name. A press with a
modifier key, and a member whose space the visitor may not see, go to the space as before.

Data: the member's space page, read as the visitor reads it.

#### `account-notifications`

For signed-in members, the notifications join the account menu, as Discourse's user menu holds them, instead of a bell
of their own: the avatar carries the unread count (`span.account-notifications__count`, in place of the core's dot), and
the menu (`div.account-menu[data-enhanced="account-notifications"]`) gets two tabs along its end side
(`div.account-tabs[role="tablist"]`, arrow keys between them): the notifications (`div.account-panel--notifications`),
which it opens on, and the member's links and log-out as before (`div.account-panel--links`).

The notifications panel holds the list of `/my/notifications`, fetched as an HTMX request each time the menu opens and
added with `htmx.swap`, so its buttons work as on that page and update the count; a link at its foot leads to the page.
On the notifications page itself the menu stays as it is. A skin turns on this module or `notification-menu`, not both.

#### `short-dates`

Times read as Discourse writes them in lists and posts: each past `<time>` with a date and a time in its `datetime`,
outside post bodies and forms, shows "now", "5 min", "3 h" or "2 d" up to 30 days back, then the day without the year
within this year and the month with the year before it, in the page's language and the reader's time zone
(`Intl.DateTimeFormat`).

The server's words move to the element's `title` where it had none, the element gets `data-short-date`, and the times
are written again each minute. Future times (deadlines) and dates without a time keep the server's words.

A timeline (`timeline`) reads as Discourse's: its first end and the date on its handle (`span.timeline__date[data-at]`,
written again as the handle moves) are the day, with the year before this year, and its last end how long ago ("3 days
ago", the day after 30 days).

#### `post-menu`

A post's actions as Discourse's post menu shows them: the like, a link, the "more" menu and Reply.

Each floor's actions get a button that copies the floor's address (`button.post-menu__link`, before the post's tools;
the address of the floor's time link), which says so in a status line for screen readers (`p.post-menu__status`,
`role="status"`, one per page) and is marked `data-copied` for two seconds; where copying is refused, the status line
shows the address.

Where the floor has its tools menu (`div.mod-tools`, which `post-tools-menu` folds), the bookmark, the downvote, the tip
and Quote move into it, first among its items, each marked `data-post-menu`; a control named only for screen readers
gets its name in view too (`span.post-menu__label`, `aria-hidden`). Floors that arrive later and controls an answer
replaces get the same. Without the tools menu (visitors) the controls stay in the row.

#### `head-menus`

The less used actions of a member's head and a board's head fold into a menu, as Discourse keeps them behind "more" on a
user's page and behind the bell of a category.

- On a member's space (`[data-profile-head]`, also inside the `user-card` module's card) the block control and the
  report link of someone else's head move into `details.head-menu.head-menu--member` after the other actions, its toggle
  a "more" button;
- on a board's page everything `div.board-head__actions` holds (follow, hide, block and their note) moves into
  `details.head-menu.head-menu--board` in their place, its toggle a bell.

Each toggle (`summary.head-menu__toggle`) is named for screen readers and holds `div.head-menu__items`; one menu is open
at a time, a click outside or Escape closes it, and Escape returns the focus to its toggle.

#### `code-copy`

Each code block of a post (`pre > code` in `div.prose`, marked `data-enhanced="code-copy"`) gets a button at its top end
that copies its code (`button.code-copy`, named for screen readers), in view while the pointer or the focus is on the
block (always on touch screens); it says what it did in a status line (`p.code-copy__status`, `role="status"`, one per
page) and is marked `data-copied` for two seconds, or says the code could not be copied.

#### `image-viewer`

An image in a post (`img` in `div.prose`, at least 64px wide as drawn, not an emoji, not in a thread card or a preview;
marked `data-enhanced="image-viewer"`, with a zoom cursor) opens over the page at full size when pressed, instead of
following a link around it: a modal `dialog.image-viewer` named by the image's alt text, with the image
(`img.image-viewer__image`; the file a link around it leads to, where that is an image), its alt text as the caption
(`figcaption.image-viewer__caption`) and a close button (`button.image-viewer__close`).

Escape, the button or a press outside the image closes it, and the focus goes back to what opened it. An image without a
link is given `tabindex="0"`, `role="button"` and a name, so Enter opens it; Enter on an image's link does too.

#### `last-visit`

A list marks where the reader's last visit ended, as Discourse's "last visit" line: this browser keeps when the reader
last opened a page here (`localStorage`, `gonof:visit`), and a page opened more than an hour after that starts a new
visit, whose mark is the previous visit's last page.

On the newest-replies list of the home page and of a board (no other sort, no category), `li.last-visit` (its words for
screen readers too) goes before the first thread, pinned threads aside, whose last activity (`time.row-meta__time`) is
older than the mark, when newer threads stand above it; rows the next page brings are looked at too, until the line is
placed. Where storage is refused there is no line.

## The admin page

Appearance › Skins (`/manage/skins`, administrators only, see [roles.md](roles.md)) works without JavaScript:

- **Skin of the site**: choose a skin and palette for the whole site, or preview it.
- **All skins**: every skin of every source with its version, whether it is usable and why not, its problems and
  warnings, a preview button for usable skins and a delete button for imported ones.
- **Import a skin**: upload a pack. A pack that breaks a blocking rule is refused with every problem listed. A pack
  with warnings, or one that replaces an imported skin of the same id, is shown with its warnings for confirmation;
  the confirmation carries the pack back and is refused if the warnings or the row it replaces changed meanwhile.
  Imports record `skin.import` (with the number of confirmed warnings), deletes `skin.delete`. The delete button and
  the confirmation name the imported row by its version and its pack's SHA-256 (`content_hash`): a skin deleted and
  imported again under the same id starts at version 1 again, so a form shown for the earlier import is refused
  (a delete answers 409; a confirmation is shown again for the row there now).
- **Instance directory**: "Rescan" reads `$GONOF_HOME/skins/` again here and, through the cache broadcast, in every
  other process.

`/manage/skins` itself always uses the built-in default skin without seed colors, so a skin that breaks pages can
always be switched back there. The seed colors have their own page, Appearance › Colors ([styles.md](styles.md),
"Seed colors"); a domain's page under Multiple domains chooses its skin and its colors.

## Editing a layout

Appearance › Layout (`/manage/layout`, administrators only) edits the places of the site's layout document, or with
`?domain=<id>` (linked from the domain's page) the places of one domain. It works without JavaScript: every action is a
form button.

- **Places.** Each place lists the blocks it shows and where they come from. A place the document does not set shows
  the next layout's blocks; **Change this place** takes them into the document to change them here, and **Follow the
  site** (a domain) or **Use the skin's or the default blocks** (the site) leaves the place to the next layout again.
- **Blocks.** **Move up**, **Move down** and **Remove** change a place's list. **Add a block** chooses the kind of block
  the place takes, then a form generated from that source's parameter lists ([data.md](data.md)): the view, the
  parameters, a title from the list of title keys or written in English and Simplified Chinese, who sees it, and
  whether it stays on phones. New blocks get ids from their source (`threads-1`).
- **Home page.** What the home page opens with ("Board directory home"): what the next layout chooses (the site's
  for a domain, the skin's for the site), the thread list, or the board directory above it; saved to the draft like
  the places.
- **Draft.** Every change is saved to a draft, `settings.layout_draft.site.{body,title,updated_at}` or
  `settings.layout_draft.<domain id>.…`, after the strict checks of a saved layout; visitors never see it. **Preview the
  draft** shows it to this administrator on every page (on the domain's own address for a domain's draft), with the
  preview bar; **Publish the draft** reads the draft under a lock on its rows, checks it strictly, writes the places and
  the home page into the document under the same locks and checks as a skin choice, records `layout.save` with the
  places and the home page before and after and deletes the draft, all in one transaction, and ends the preview; a
  draft saved meanwhile waits for that transaction, so it is neither lost nor published unseen. **Discard the draft**
  deletes it. Deleting a domain deletes its draft too.
- **Pages left open.** Every form that changes the layout (the add form included) carries the revision of the layout
  the page showed: a hash of the places and home page the editor works on, the draft's or, without one, the
  document's. Move up, Move down and Remove name the block by its id. A form whose revision is no longer the layout's,
  because another tab or administrator changed it, or that names a block the place no longer lists, changes nothing and
  answers 409 with the editor as it is now and a note saying so; the revision is compared again under the draft's lock
  in the transaction that writes. The preview bar's **Publish** carries no revision and publishes the draft as it is.

**Changing skins.** When the document whose skin changes (the site's at `/manage/skins` and through the preview bar's
**Publish**, a domain's on its page) sets places of its own, choosing a skin first asks: **Keep my layout**, or **Use the new skin's layout**, which clears the
document's places and home page so the new skin's `[layout]` and `frame.home` (or the defaults) show (recording `layout.save` after `skin.select`).
The question lists the places the document sets (and `home` when it chooses the home page) and the blocks the new
skin would not show (side navigation blocks
under a skin without side navigation). A document that sets no places follows the new skin directly. `based_on`
records the skin and version the choice was made from.

## Preview

"Preview" shows a skin, or unsaved seed colors, to the administrator who started it, on every page, without changing
what anyone else sees. The choice lives in a cookie sealed with the cookie key (`gonof_skin_preview`, eight hours) and
is applied only while the signed-in member is that administrator; publishing, exiting and signing out clear it. A
preview of a skin shows it with the colors the page has anyway (the site's or the domain's seeds, derived again for
that skin); a preview from Appearance › Colors shows the entered seeds over the site's skin and replaces any preview of
a skin; **Preview on this domain** on a domain's page (Multiple domains) shows that domain's chosen colors (its own
seeds, the skin's own colors, or the site's when it follows the site) over the domain's skin, on that domain's address
only, and publishing it saves them as the domain's; a preview of a layout draft ("Editing a layout") shows the draft's places over the skin and colors the page has
anyway. A bar at the top of every page offers **Publish** (make the skin the site's, recording `skin.select`, after
the same question as choosing it when the site's layout sets places ("Editing a layout", "Changing skins"); save the
colors as the site's, recording `skin.colors`; or publish the layout draft, recording `layout.save`) and **Exit
preview**. Pages of signed-in members are never stored
by shared caches (`private, no-store`) and the anonymous caches are not used for them; the stylesheet of a skin no
page uses is served `private`, and that of previewed colors only to the administrator previewing them, `private` too
(see "The stylesheet of a skin").

**Visitor preview.** Members never see what a visitor sees (the sign-in buttons, no member card, the blocks shown to
`guests`), so an administrator can also make a link that shows a skin as visitors see it: **Visitor link** beside a
skin at `/manage/skins`, or under "Skin of the site" for a chosen palette, shows the address
`/skin-preview?k=<sealed>`. Nothing is stored; the link carries the skin, the palette, the administrator and the
expiry, sealed with the cookie key, and lasts as long as an administrator's preview. Whoever opens it signed out (a
private window, another browser) gets the cookie `gonof_skin_visitor` and the home page, and sees the skin with the
colors the page has anyway on every page, under a bar saying so with **End the preview**
(`/skin-preview/end`, which clears the cookie). Someone signed in who opens it is told to open it signed out, a
member's requests ignore the cookie, and an administrator's own preview cookie never applies a visitor preview. The
stylesheet of the skin with the seeds a page of the site uses is compiled for a request that carries the visitor
preview, as for an administrator's preview of that skin. Pages are `private, no-store` like every page, and the
anonymous caches hold data only, never a page's skin, so a visitor preview reaches nobody else.

## The hooks

The hooks are a contract: renaming or removing one needs a reason and an update of this document, and new hooks are
added here when they are added to the templates. `apps/web/tests/skin_hooks_http.rs` renders the home page, a board
page, a child board, a thread page, a member's space, search and the forum directory, and fails when a hook listed
here is missing. The general rules for class names and state attributes are in [styles.md](styles.md),
"Class names". The default look does not use the optional elements, so outputting them changes nothing a visitor
sees.

## List rows

Thread lists (the home page, board pages and search, `templates/home/index.html`) and the cross-forum pins above
page 1 of a board (`partials/cross_pins.html`) use `ul.rows.rows--topics`. Each `li.rows__item` carries:

| Attribute | Value |
| --- | --- |
| `data-thread-id` | The thread id. Scripts use it too (scroll restoration, the recent threads card). |
| `data-maxposition` | The thread's highest floor number, the `N` of its last `#floor-N`. `site.js` compares it with the floor the reader last saw ("Unread"). |
| `data-board` | The `fid` of the thread's own board (a child board, not its parent). |
| `data-kind` | The thread's category: `bounty`, `redpacket`, `lottery`, `poll` or `news`. Ordinary threads have no `data-kind`. |
| `data-state` | Space-separated, in this order: `pinned` (at any pin level), `featured`, `closed` (locked). Absent when none applies. Select one state with `[data-state~="closed"]`. |

The reply and view counts of a row (`row-meta__replies`, `row-meta__views`, in the main list and the pins block) carry
`data-heat="1"`, `"2"` or `"3"` once the count reaches the first, second or third of the site's heat thresholds
(Appearance › Display, "Busy reply counts" and "Busy view counts", `settings.display.heat_replies` and `heat_views`;
by default 20, 50 and 100 replies, 1,000, 2,000 and 3,500 views), and no `data-heat` below the first. The default look
does not use it. Like the other attributes it is the same for every visitor; a changed threshold reaches cached pages
within their lifetime.

`data-state` says what the thread is, whatever the list shows: in the "Pinned" view every row is `pinned`, although
the list leaves out the "Pinned" tag there. `rows__item--pinned` keeps marking the rows the list shows as pinned.
Every such row after the first one a page shows also carries `rows__item--pinned-extra`: the first cross-forum pin
stays unmarked, or without cross-forum pins the list's first pinned row, and the rest are marked. The core hides the
marked rows from 760px down, so phones keep one pinned row above the list. It does so in the `core` layer: a skin that
sets `display` on rows on phones writes `.rows--topics > .rows__item--pinned-extra { display: none }` after that rule
to keep the one row, or leaves it out to show every pin.
These attributes are the same for every visitor, so lists stay cacheable; whether a row is unread is added in the
browser ("Unread").

Inside the row:

| Class | What it holds |
| --- | --- |
| `row-labels` | The tags of the headline (pinned, featured, category) and the pin and lock icons, before `row-title`. It is `display: contents`, so the tags stay items of the headline's flex row; it is left out when the row has none of them. |
| `row-icon--pinned`, `row-icon--locked` | In `row-labels`: `span.row-icon` with a pin on rows that show the "Pinned" tag, and with a lock on locked threads, each with `sr-only` text ("Pinned", "Locked"). The pin stands in for `.tag--pinned`, which the core hides in these lists; nothing else in a row says that a thread is locked. |
| `row-meta__author` | The author: an icon and `.row-author`. |
| `row-meta__board` | The board, where the row names it: a child board's thread in its parent board's list (`[data-child-forum]`), and every cross-forum pin. |
| `row-meta__replies` | The reply count (see "Counts"). In the main list it is an icon and the number, named for screen readers by its `aria-label`; in the pins block the number and the word. |
| `row-meta__views` | The view count, after the reply count and built the same way: an icon and the number in the main list, the number and the word in the pins block, named by its `aria-label` in both. Approximate ([queries.md](queries.md), "Views"). |
| `row-meta__last` | The last replier, when the thread has replies. |
| `row-meta__time` | The time of the last activity, a `<time>` (see "Times"); in the main list its `title` is the full date. |
| `row-meta__likes`, `row-meta__word` | Optional elements ("Optional elements"): the opening post's likes, and the words under the main list's counts. |
| `row-opening-excerpt` | `p.row-opening-excerpt`, in the row body of a pinned thread after `row-meta`: the start of the opening post as plain text, at most 120 characters (the thread row's copy, `opening_summary`, docs/queries.md, "Copy columns"); left out while the thread is withdrawn or erased. Two lines at most. |
| `row-posters` | `span.row-posters`, after the row body and before `row-end`: `span.row-poster` for the author (`row-poster--author`, first) and each recent poster, the one who wrote the last reply marked `row-poster--latest`; each holds an avatar like `row-avatar`'s and the member's name in `sr-only`, after an `sr-only` "Posters". The recent posters are the distinct authors of the thread's latest 30 visible floors other than the author, at most four, the most recent last, without deleted accounts and members the viewer blocked ([queries.md](queries.md), "List posters"); a cross-forum pin has only the last replier. The core shows the recent posters as 24px avatars from 901px up and leaves the author's copy out, since `row-avatar` shows the author. |
| `row-tagline` | `span.row-tagline[data-optional]`, an optional element ("Optional elements"): last in `row-headline`, after `row-title`, `row-pages` and the `row-unread` words, a copy of the board badge (`a.board-chip`, `hidden` where the badge of `row-end` is) and the time the thread began (`time.row-meta__started`), for a skin that sets the title over a line of labels with the board and the time in it. |
| `row-end` | `span.row-end > a.board-chip`, the end of the row: the thread's board as a badge and a link, filled with the board's color with its glyph before the name ("Board colors and glyphs"). It stands in for `row-meta__board`, which the core hides in these lists. On a board's own page it carries `hidden` in the rows of that board, where it would name the page's board, so only the rows that name a board of their own (a child board's threads, and the cross-forum pins) show it; search results keep every badge. From 640px down it goes under the row's text. |

In these lists the core shows the author by the row's avatar and keeps `row-meta__author` for screen readers (hidden on
screen the way `sr-only` is, "Text for screen readers only"), sets the title in `--text-strong` and an unread row's
title heavier ("Unread"), and gives rows no ground of their own, pinned ones included. A skin that wants any of it
otherwise says so in its stylesheet.

Other lists use the same names for the same items where they have them: a member's space (`user/profile.html`:
`row-meta__board`, `row-meta__time`, `row-meta__replies` on threads, and `row-labels` around the category tag) and the
following feed (`social/feed.html`: `row-meta__author`, `row-meta__time`, `row-meta__board`, `row-meta__replies`).
They carry no `data-board`, `data-kind` or `data-state`. The forum directory (`site/forums.html`) has
`row-meta__threads` and `row-meta__today` for its two counts, and each of its rows, child boards included, carries
the board's `data-board`.

The toolbar over the main list (`div.list-toolbar`) holds its filters in `div.list-toolbar__filters`: the sort tabs
`nav.tabs.tabs--sort` (with the optional forum directory tab, "Optional elements"), then the category tabs
`nav.tabs.tabs--categories`; the new-thread button (`a.list-toolbar__compose`) follows. Select either group by its
modifier, not by its place.

The thread search page (`/search`) has its own search box under its scope tabs, as Discourse's search page has, in
every skin: `div.list-toolbar.thread-search-bar` with `form.thread-search-form[role="search"]` (the field
`input.thread-search-input#thread-search-q`, named "Search threads", and a button) and, once a search found threads,
`p.thread-search-count` with how many matched ("5 threads found", or "More than 20000 threads found" where the
count stopped at the list's cap, docs/queries.md). In its rows' titles each match of the words is in `<mark>`, matched
as the search matches them: case-insensitively through MySQL's lower-case mapping (`db/lower.rs`).

## Thread pages

`article.thread` (the thread head and the opening post) carries `data-board` with the `fid` of the thread's own board, so
the board variables reach the thread head ("Board colors and glyphs"). The thread, its replies and the reply box stand on
the page ground without cards.

| Element | What it holds |
| --- | --- |
| `span.thread-head__board > a.board-chip` | First in the thread head's tags (`p.thread-head__tags`): the thread's own board as a badge and a link, the breadcrumb's last item, drawn like the board badge of list rows. It stands in for the breadcrumb over the thread (`.topic__main > .crumbs`), which the core leaves out; a skin may show it again. |
| `a.thread-head__reply` | First in the thread's tools (in the head, or after the floors under `frame.thread_actions_foot`, "Frame"): a "Reply" button linking to `#reply-editor`, the reply box, which every thread page has (for locked threads and visitors who cannot reply it holds the notice instead of the editor). The core shows it from 760px down, where the aside with its Reply button folds away. |
| `a.floor__action--reply` (opening post) | In the opening post's actions, after Quote: "Reply", linking to `#reply-editor` like the head's shortcut, as the floors have it. |
| `svg.floor__action-icon` | First in each floor's Reply and Quote action (`a.floor__action--reply`, `a.floor__action--quote`), whose text is in `span.floor__action-label`. The icon is a `<use>` of a symbol the thread page defines once (`#action-icon-reply`, `#action-icon-quote`), 14px, drawn in the text color; the Reply arrow mirrors in right-to-left pages. A stylesheet that shows only the icon must keep the label readable, hidden visually the way `sr-only` does it ("Text for screen readers only"), not with `display: none`, or the link loses its name. |
| `a.floor__context-parent`, `a.floor__context-root` | In a reply's context line (`p.floor__context`): the link to the post it answers ("Reply to name"), and, in the flat view only, after it the link to the top-level floor it is nested under ("#3"). A nested reply in the nested view has only the first. |
| `span.floor__context-avatar` | In a reply's context line (`p.floor__context`, "Reply to … · #3"), while the post it answers can be shown: that post's author's avatar, drawn between the arrow and the link. Left out when that post is hidden (itself, or with the floor it is nested under), withdrawn or erased, its author's account is deleted, or the reader blocked its author. The start of what that post says follows as an optional element ("Optional elements"). |
| `a.floor__replies` | In the flat view, after the actions of a top-level reply that has nested replies: "Show replies", a link to the reply in the nested view, where its nested replies are. The `inline-replies` module ("Behavior modules") opens them under the reply instead. |

A post's actions (`div.actions-bar`) are quiet buttons at the end side of the post, and nested replies
(`ol.sub-replies`) hang on a rule at their start edge. A quiet button keeps its state: a pressed favorite, like or
downvote (`aria-pressed="true"`, a locked thread's favorite `data-active="true"`) its color (`--favorite-text`,
`--reaction-active`, `--text`) and filled icon, and a tipped post's button (`data-tipped`) its ground
(`--warning-soft`). A skin that restyles the buttons leaves these states out of its rules, as the built-in skins do
(`.actions-bar .icon-button:not([aria-pressed="true"], [data-active="true"], [data-tipped]):hover`). Each reply's link to the same floor in the other view
(`a.floor__switch`) is in the page and left out by the core, since the switch over the replies does that for all of
them; a skin may show it.

## Counts

A count shown with a word is split into the number and the word, so that a stylesheet can, for example, put the
number above the word:

```html
<span class="row-meta__replies"><span class="stat"><span class="stat__value">6</span> <span class="stat__label">replies</span></span></span>
```

- `stat` holds the count; `stat__value` is the number, written the way the language writes numbers (as `{ $count }`
  in a translation would be), and `stat__label` the word.
- The order and the space between them come from the translation: English writes "6 replies", and Simplified
  Chinese puts the word first in some of these counts. Each such count has two messages, the word (`…-label`, which picks its plural form from
  `$count`) and the order (`{ $value_html } { $label_html }`); see [translating.md](translating.md), "Rules for
  messages". The text reads exactly as one message did.
- `stat` is an element of its own inside the meta item, so the space between number and word survives the meta
  item's flex layout.
- Counts shown without a word keep `stat` and `stat__value` only: the reply and view counts of the main list, whose
  words are in the `aria-label`.
- **Shortened counts.** The counts of lists are written in full below 10,000 and shortened from there, in the
  language's own units and rounded down, with one decimal below a hundred units: `12.3k`, `123k`, `1.2M` in English,
  `1.2万`, `123万`, `1.2亿` in Simplified Chinese ([translating.md](translating.md), "meta.ftl"). A shortened
  `stat__value` carries the whole number as its `title`:
  `<span class="stat__value" title="12,345">12.3k</span>`; one written in full has no `title`. These are the like,
  reply and view counts of list rows and cross-forum pins, the counts of the board directory, the board head and the
  forum directory (posts in all among them), the reply counts of a member's space and the following feed, and those of the `threads` blocks (`list`,
  and `mini-list`, whose `mini-list__count` has no `title`). The thread page's counts and the figures of profiles and
  statistics stay whole.

Counts split into number and word: the reply and view counts of cross-forum pins and of the thread summary, the reply count of threads in a
member's space and in the following feed, and the board counts: threads, posts today and the optional posts in all. The thread head
shows its reply and view counts as one phrase each, `span.thread-stats__count` and `span.thread-stats__views`.

## Times

Every time shown in lists (home, boards, search, cross-forum pins, a member's space, the following feed), on the
thread page (the opening post, each floor and nested reply, highlighted replies, the thread summary) and the sign-up date on profiles and
in member search is a `<time>` element whose `datetime` is the instant in UTC to the second:

```html
<time class="row-meta__time" datetime="2026-09-08T01:58:00Z" title="Sep 8, 2026, 01:58">Sep 8, 01:58</time>
```

The shown text and the `title` follow the site's time settings as before. A script that writes times itself reads
`datetime`. On the thread page each post's time sits in a link to its floor, `a.floor__time` (the same address as the
floor number, `a.floor__number`), so a skin may leave the number out and keep a way to the floor. The sign-up date sits inside a translated sentence ("Joined …") and passes through a markup slot. The
profile's "Last seen" is not a `<time>`: it is only shown to the day, and an exact instant would publish more than
the page says.

## Optional elements

These elements are in the page but hidden in the default look: they carry `data-optional`, and `site.css` gives
`[data-optional]` `display: none`. A later rule that sets `display` shows them (unlike `hidden`, which always hides).
Hidden with `display: none`, they are not read by screen readers either, so each one notes what it stands in for: a
stylesheet that shows one should hide what it replaces, so that nothing is read twice.

#### `div.rows-head[data-optional]`

Before the topic list and the cross-forum pins of the home page, board pages and search, when the list has rows: the
column heads `span.rows-head__topic`, `span.rows-head__replies`, `span.rows-head__views` and `span.rows-head__activity`,
in the page's language, with `aria-hidden="true"`.

Stands in for: Nothing: every count of a row is named by its `aria-label`, so the heads are for the eye only.

#### `a.block-nav__home[data-optional]`

In the `nav-boards` block ("Core blocks"), before the heading over the board tree: a link to all threads (`/`,
`aria-current="page"` on the home page's thread list).

Stands in for: Nothing: the link adds a shortcut.

#### `p.row-last-excerpt[data-optional]`

In the row body of a topic list row or cross-forum pin whose thread has replies, after `row-meta`: the start of the last
reply as plain text, at most 120 characters, without spoilers, images, quotes, or the text of mentions and attachment
links (the `last_reply.summary` of the `threads` data source, [data.md](data.md), from the thread row's copy). Left out
for a member who blocked the one who wrote the reply.

Stands in for: Nothing: no other element of a row shows what the last reply says.

#### `span.board-dir__last-excerpt[data-optional]`

In the board directory ("Board directory home"), in `p.board-dir__last-text` between the latest thread's title and who
posted: the same excerpt of that thread's last reply, while it has one.

Stands in for: Nothing.

#### `div.thread-summary[data-optional]`

In `article.thread`, after the opening post: `div.thread-summary__created` (the label "Created" in
`span.thread-summary__label`, the author's avatar in `span.thread-summary__who` with the name in `sr-only`, and the
`time.thread-summary__time` the thread began), `div.thread-summary__last` (the same for the last reply, while the thread
has replies), and the reply and view counts as number and word, `div.thread-summary__replies`
(`id="thread-summary-replies"`, which a reply posted with HTMX replaces out of band) and `div.thread-summary__views`.

Under a skin with `frame.thread_participants = true` it goes on with `div.thread-summary__likes` (the likes of all the
thread's floors that count) and `div.thread-summary__posters` (`id="thread-summary-posters"`, the members who posted,
which a reply posted with HTMX replaces out of band), built like the reply count, `div.thread-summary__reading` (the
minutes the whole thread takes to read, its floors' characters at 500 a minute, rounded up) and
`div.thread-summary__links` (the addresses in its floors), each while there are any, and `ul.thread-summary__people`
(named "Most active members"): the avatars of the members with the most posts in the thread, most first, at most five,
each linking to the member's space with the name in `sr-only` and as its title; deleted accounts and members the reader
blocked are left out.

After them, in a thread with ten replies or more some of which have likes, `a.thread-summary__top[data-optional]` leads
to the thread's most liked replies (`?view=top`, as Discourse's "Top replies" filter: at most 20, in floor order on one
page under a note with the way back, `p.replies-top-note`, the page's own top replies box left empty), and on that page
back to all of them (`thread-summary__top--on`).

The likes and people take one more statement and the reading time, the links and the liked replies another
(docs/queries.md, "Thread page"); everything else comes from the thread row.

After the opening post, where the thread has both views, the summary ends with
`nav.tabs.tabs--switch.thread-summary__switch[data-optional]`, the switch between the nested and flat views as the
replies head writes it (`div.replies-head`), which a stylesheet that shows it hides.

In a thread with ten replies or more, a second copy follows the floors inside the replies section, before the reply box:
`div.thread-summary.thread-summary--foot`, without the ids and the switch; a reply posted with HTMX brings the section
back whole, so its counts follow (the likes and people then take their statement after the reply too).

Stands in for: The head's `span.thread-stats__count` and `span.thread-stats__views`, which a stylesheet that shows the
summary may hide.

#### `p.board-head__counts[data-optional]`

In the board head, after `div.board-head__top`: the board's thread count (`span.row-meta__threads`) and posts today
(`span.row-meta__today`), each split into number and word like the forum directory's ("Counts"), a parent board together
with its child boards. Only where the board statistics have them: a board anonymous visitors can read, on a site whose
forum directory shows statistics.

Stands in for: Nothing: no other element of a board page shows them.

#### `summary.mod-tools__toggle[data-optional]`

First in a post's tools (`div.mod-tools > details.mod-tools__more`), before `div.mod-tools__items`, which holds the
links: the toggle of that disclosure, an icon with the `aria-label` "Post tools". The disclosure is written open, so
hidden it changes nothing.

Stands in for: Nothing. Showing it lets the reader close the tools; the `post-tools-menu` behavior module ("Behavior
modules") is what makes them a menu.

#### `span.thread-stats__posters[data-optional]`

In the thread head's counts, between `span.thread-stats__count` and `span.thread-stats__views`
(`id="topic-poster-count"`, which a reply posted with HTMX replaces out of band): how many members posted in the thread,
its author included, as one phrase ("6 posters"). It counts the members with a post in the thread that is neither hidden
nor withdrawn ([queries.md](queries.md), "Count tables").

Stands in for: Nothing.

#### `a.block-outline__reply[data-optional]`

Last in a `thread.outline` block in its `timeline` view that shows the page's own thread: a "Reply" button linking to
`#reply-editor`, with the Reply icon; the `timeline` module keeps it under the scrubber.

Stands in for: Nothing: it adds a shortcut.

#### `span.row-tagline[data-optional]`

Last in `div.row-headline` of every topic list row and cross-forum pin, after `row-title`, `row-pages` and the
`row-unread` words `site.js` writes after the title: the end of a line of labels, `a.board-chip` (a copy of the badge
in `row-end`, the same link, `hidden` on its own board's page as that badge is) and then `time.row-meta__started`,
which is optional on its own. It is a wrapper so that a stylesheet can give the headline a box of its own, holding the
title, the labels and these two, in a grid whose other cells are the row's counts: the badge of `row-end` is outside
the row body, and a grid cell holds one item.

Stands in for: `span.row-end`, which a stylesheet that shows the copy hides, so that the board is read once.

#### `time.row-meta__started[data-optional]`

In `span.row-tagline` of every topic list row and cross-forum pin, after its board badge: the time the thread began, a
`<time>` written like `row-meta__time` ("Times"), with the full date as its `title`. It is hidden while the wrapper is,
so a stylesheet shows both. It keeps its name from when it was in `p.row-meta`, before the counts.

Stands in for: Nothing.

#### `span.row-meta__likes[data-optional]`

In `p.row-meta` of every topic list row and cross-forum pin, before `row-meta__replies`: the likes of the thread's
opening post, named by its `aria-label` and built like the reply count (an icon and the number in the main list, the
number and the word in the pins block), shortened like the other counts of lists ("Counts"). The thread row keeps a copy
of the count ([queries.md](queries.md), "Counter columns"), so the list reads nothing more.

Stands in for: Nothing.

#### `span.row-meta__word[data-optional]`

Last in each of the main list's `row-meta__likes`, `row-meta__replies` and `row-meta__views`, with `aria-hidden="true"`:
the count's word as the column heads write it ("Likes", "Replies", "Views"), for a stylesheet that writes it under the
number.

Stands in for: Nothing: the item's `aria-label` names the count. A stylesheet that shows the words may hide the icons.

#### `a.list-toolbar__compose--guest[data-optional]`

At the end of the list toolbar for visitors, where members have the new-thread button: the same
`a.button.list-toolbar__compose` to the new-thread page, "Log in to post", which sends them to sign in first.

Stands in for: Nothing.

#### `nav.crumbs[data-optional]`

On a top-level board's page, where a child board's page writes its breadcrumb: the trail to the home page, one link.

Stands in for: Nothing: the header's links lead home too.

#### `span.row-meta__posts[data-optional]`

After `row-meta__today` wherever a board's counts are written: the board directory (`board-dir__counts`), the board head
(`board-head__counts`) and the forum directory: the board's posts in all, its threads and their visible replies, split
into number and word like the thread count ("Counts") and shortened like it.

Stands in for: Nothing. A stylesheet may show it in place of the posts today.

#### `span.floor__context-excerpt[data-optional]`

Last in a reply's context line (`p.floor__context`, "Reply to … · #3"), after the avatar of the author it answers
(`span.floor__context-avatar`, "Thread pages") and under the same conditions: the start of what that post says as plain
text, at most 100 characters, without spoilers, images, quotes, or the text of mentions and attachment links.

Stands in for: Nothing.

#### `span.account-nav__name[data-optional]`

In the header's account toggle (`summary.account-nav__toggle`), after the avatar, with `aria-hidden="true"`: the
signed-in member's name in view.

Stands in for: Nothing: `span.sr-only[data-current-user]` names the toggle for screen readers either way.

#### `svg.floor__edited-icon[data-optional]`

First in each floor's `span.floor__edited`, a pencil.

Stands in for: The word "Edited" (`span.floor__edited-label`), which a stylesheet that shows the pencil keeps for screen
readers; the span carries it as its title.

#### `p.list-end[data-optional]`

After the last page's page links of the home page's and a board's list (not search), last in `.listing__main`: there are
no more threads, with links to the forum directory and the newest threads; the `infinite-scroll` module brings it along
with the last page.

Stands in for: Nothing.

#### `p.thread-more[data-optional]`

At the end of a thread page's main column, after the thread foot: where to read on, the thread's board and the newest
threads, as Discourse ends a topic.

Stands in for: Nothing.

#### `span.thread-head__icons[data-optional]`

In the thread head of a pinned or locked thread, before the title: the pin and lock icons as the lists write them
(`span.row-icon--pinned`, `span.row-icon--locked`, "List rows", with `sr-only` text).

Stands in for: The head's `.tag--pinned`, which a skin that shows the icons hides; nothing for the lock.

#### `a.masthead__back.masthead__back--thread[data-optional]`

In the header of a thread page, before the brand (not under the phone header with the page's title, which has its own
back button): a back button to the thread's board, as the phone header's, named "Back"; the core sizes it, a skin shows
it (`display`).

Stands in for: Nothing: the brand and the drawer lead home too.

#### `li[data-optional]` in the `nav-site` block

After the leaderboard, for signed-in members: their threads and messages, and for staff content management ("Core
blocks").

Stands in for: The account menu's links, which stay.

#### `p.site-intro__welcome[data-optional]`, `form.site-intro__search[data-optional]`

In the `site-intro` block ("Core blocks"), after the site's name: a welcome, "Welcome to {site}!" for visitors and
"Welcome back, {name}!" for members, and after the description a search form (`role="search"`, to `/search`) with its
field `input.site-intro__query` (labelled for screen readers) and the button `button.site-intro__submit`, as Discourse's
welcome banner.

Stands in for: The welcome stands in for `p.site-intro__name`, whose words it holds; the search for nothing (the
header's search stays).

#### `a.tabs__item.tabs__item--boards[data-optional]`

On the home page, last in the list toolbar's sort tabs: the forum directory (`/forums`), as Discourse's "Categories"
sits beside "Latest".

Stands in for: The side column's or footer's link to the directory, which stays.

#### `nav.tabs.forum-directory__tabs[data-optional]`

In the forum directory, first in its pane: the home page's four sort tabs as links, then the directory itself
(`tabs__item--boards`, `aria-current="page"`).

Stands in for: Nothing: the page keeps its heading.

#### `p.row-latest[data-optional]`

In the forum directory (`/forums`), in the row body of each top-level board, before its child boards: the board's latest
thread (the `boards` source's `last_post`, the board directory's cached statements), its title as a link
(`a.row-latest__title`) and when (`time.row-latest__time`), after the screen-reader words "Latest thread:"; left out
where the latest poster is someone the visitor blocked.

Stands in for: Nothing: the directory has no other teaser.

#### Other hooks

Two more hooks change the default markup without hiding anything:

- **Breadcrumb separators** are empty `span.crumbs__sep` elements with `aria-hidden="true"`; `home.css` draws the
  "›" with `::before` and mirrors it in right-to-left pages. A stylesheet can draw something else or nothing.
- **The thread page's category tag** has the same class as in lists (`tag--bounty`, `tag--redpacket`,
  `tag--lottery`, `tag--poll`; `news-badge` for news), so it has the category's color there too; a plain thread's
  ("Normal") is `tag--plain`, so a stylesheet can leave it out. Each kind's color is also `--tag-color` on the tag
  ([styles.md](styles.md), "Tag colors"), so a stylesheet that fills tags or draws a dot writes one rule for all
  kinds.
- **Counts of nothing.** The counts in a post's actions (`span.actions-bar__count` of the like, bookmark, downvote and
  tip controls) carry `data-zero` while they are 0, so a stylesheet can leave the number out.
- **Quote heads.** On a thread page, a paragraph that holds only a quote link (`[…](post:N)`) right before a block
  quote is `p.post-quote__head`, so a stylesheet can draw the two as one box; where the quoted post is one of the
  thread's own that counts, its link names it ("name · #3") instead of "Quoted post" (docs/queries.md, "Thread
  page").
- **Mentions.** A mention of a member in a post (`[@name](member:N)`, what the editor's mention menu writes) is
  `a.mention`, linking to the member's space with "@" and their current name. Only these links carry it: a link a
  member writes to someone's space by hand, or to any address with `/space/` in it, is an ordinary link, and so is a
  mention of an account that no longer exists (it names a deleted user and links nowhere). Members cannot write the
  class themselves. The default look draws a mention like the post's other links (`prose.css` styles `a.mention` with
  the links that have no class); select mentions by the class, not by the link's address, which carries the site's
  path prefix and changes with the routes.
- **Edited.** A floor's `span.floor__edited` holds its word in `span.floor__edited-label`, carries it as its title,
  and has an optional pencil before it (`svg.floor__edited-icon`, "Optional elements").

## Page data

Every page built on `layout/base.html` has one data block in its `<head>`:

```html
<script type="application/json" id="gonof-page">{"v":1,"type":"thread","tid":103,…}</script>
```

Read it with `JSON.parse(document.getElementById('gonof-page').textContent)`. Like the JSON-LD blocks, it is data and
not a script, so the Content-Security-Policy allows it without a nonce; `<`, `>` and `&` in values are written as
JSON escapes (`<`), so no value can end the element. It holds only what the page shows (and when the server wrote
it), and nothing personal: no `me.*` data source and nothing a page shows only about its viewer. The records of the
page's data-source blocks are those this visitor sees on the page (filtered by the boards they may read and the
members they blocked, like every list), so a member's block can differ from an anonymous visitor's there.

Version 1 has these fields, always all of them, `null` where a field does not apply. It only grows: a new field is
added to every page, and removing or changing one means a new `v`.

| Field | Value |
| --- | --- |
| `v` | `1`. |
| `type` | `home` (`/`, `/page-N`), `board` (`/<slug>`), `thread`, `member` (`/space/<uid>` and its tabs), `search` (`/search`), or `other` for every other page. |
| `tid` | The thread of a thread page. |
| `fid` | The board of a board page; the board of the thread on a thread page. |
| `uid` | The member whose space this is. |
| `page` | The page number of a list, a thread or a member's tab. |
| `thread` | On thread pages, `{"replies", "pages", "floors", "read_through"}`: the reply count the head shows, the number of pages in the view being read (flat or nested), the floors of this page in page order, `{"position", "pid", "at"}` each, and the floor this page counts as read up to ("Unread"). The opening post comes first on every page; in the nested view each reply is followed by its nested replies. `position` is the `N` of `#floor-N`, `at` the post time in UTC as in `<time datetime>`. Hidden and withdrawn floors are listed too, as the page shows their placeholders. |
| `site` | `{"name", "description", "language", "dir", "base", "credit_name", "index_name", "date_format"}`: this site's name (another domain's own name where it has one), its description, the interface language tag, `ltr` or `rtl`, the path prefix of a forum installed under a sub-path (empty at the root), the names of points and of the activity index, and the date style (`locale`, `ymd-dash`, `ymd-cn` or `mdy-slash`). Empty names and the description are filled with the language's defaults, as on the page. |
| `blocks` | The page's data-source blocks by block id, each the envelope `/data/v1` would answer with these parameters ([data.md](data.md)), `current` resolved: on the pages with places (the home, board and thread pages, the site's member lists and the member center, "Places and blocks"); `{}` elsewhere. Core blocks are not data sources and are not listed. |
| `directory` | On a home page that opens with the board directory ("Board directory home"), its boards in order, `{"fid", "last_post"}` each, `last_post` being `{"tid", "at", "max_position"}` of the board's latest thread (its last activity in UTC and its highest floor) or `null`; `null` on every other page. |
| `now` | The server's time as it wrote the page, in UTC to the second as in `<time datetime>`, for scripts that compare the page's times with the present without trusting the device's clock ("Unread"). |

The block describes the page as the server sent it. A boosted navigation (`hx-boost`) brings the new page's block
with its head; a fragment swapped into the page, such as a reply posted with HTMX, does not change it.

## Script events

`static/js/site.js` dispatches two events on `document`, after its own handlers:

| Event | When | `detail` |
| --- | --- | --- |
| `gonof:ready` | Once, at `DOMContentLoaded`. | None. |
| `gonof:swap` | After every HTMX swap has settled (`htmx:afterSettle`), boosted navigations included; once for each element the swap brought into the page (the new elements of an `outerHTML` swap, each part swapped out of band). | `{ target, scope }`: `target` the swapped element as htmx names it, `document.body` after a boosted navigation, and for an `outerHTML` swap the element replaced, no longer in the page; `scope` the element the swap brought into the page, the `document` after a boosted navigation, `null` when it is no longer in the page. |

```js
document.addEventListener('gonof:ready', () => enhance(document));
document.addEventListener('gonof:swap', event => { if (event.detail.scope) enhance(event.detail.scope); });
```

Behavior modules do not listen to these themselves: they register with `window.gonofModule` ("Behavior modules"),
which starts them just before `gonof:ready` and a microtask after the `gonof:swap` events of a swap. A page script that
adds markup without HTMX may dispatch `gonof:swap` itself, with what it added as `detail.target` (or `detail.scope`),
and the modules enhance it; without either they look at the whole document.

## Unread

`site.js` marks the threads with posts the reader has not seen, from what was read in this browser. Nothing of it is
sent to or kept by the server, so it works for visitors too, needs no table, and costs the lists nothing: every row
carries the same attributes for every visitor. Without JavaScript, or where the browser refuses local storage, nothing
is marked.

- **Storage.** One `localStorage` entry per reader, `gonof:<path prefix>:read:<uid>` (the prefix URL-encoded, `/` at
  the root, as for the recent threads card), with the uid from `<meta name="gonof-reader">`, `0` for visitors. The
  accounts of one browser keep separate entries and signing out clears none. The value is
  `{"since": <ms>, "threads": {"<tid>": [<floor>, <ms>]}}`: the starting point, and for each thread opened since then
  the highest floor read and when. At most 1,000 threads are kept; the least recently read go first.
- **Starting point.** The first list, directory or thread page the reader opens in a browser writes the starting point,
  a list without rows (a search without results) included: the server's time, the page data block's `now` moved on by
  as much as this device's clock has moved since the page came and taken down to the whole second as pages write
  times, or the latest time the page shows if that is later. A device clock that is fast or slow therefore moves
  nothing. Everything before it counts as read, so a new device does not mark the whole forum.
- **Reading.** Opening a thread page records the page data block's `thread.read_through` for the thread, keeping the
  higher of it and the floor already recorded. It is the highest floor such that every floor up to it is on this page
  or an earlier one of the view being read: the page's highest floor in the flat view; in the nested view, which pages
  by top-level reply and shows nested replies under their parent whenever they were posted, the page's last top-level
  reply; and on the last page of either view the thread's highest floor. A boosted navigation brings the new page's
  block; a reply posted with HTMX swaps the replies section, whose `data-read-through` carries the value for its page.
- **Marking.** A topic row (the lists of "List rows", cross-forum pins included, also after boosted navigation and
  paging) is unread when its `data-maxposition` is above the recorded floor, the difference being the number of new
  floors (nested replies included, hidden ones too); a thread without a record is unread when its last activity
  (`time.row-meta__time`) is after the starting point, with no number. A board of the board directory is unread when
  its latest thread is, by the same rules on the page data block's `directory`; only the latest thread of each board
  is looked at, so this is approximate. Other lists and data-source blocks are not marked.
- **Hooks.** An unread row (`li.rows__item`) or directory board (`li.board-dir__item`) gets the class `is-unread`, and
  `data-unread="<N>"` when the number of new floors is known. A `span.row-unread` after its title (`.row-title`,
  `.board-dir__last-title`) holds the words, "3 new replies" or "Unread", hidden on screen like `sr-only` but in the
  core layer, so a skin may show it. Read rows lose all three. The default look sets an unread row's title heavier
  (weight 600), and draws an 8px dot in `--accent` before the latest thread of an unread directory board. A topic row the reader opened in this browser and has read to its last floor gets the class `is-read`,
  as Discourse marks the topics visited; a row read only by being older than the starting point does not. The default
  look leaves it as it is.
- **Clearing.** The reading preferences (`/my/reading`, "This device") offer **Clear reading progress on this device**,
  which removes the signed-in member's entry; the next list or thread page writes a new starting point, so everything
  until then counts as read. Visitors clear it with the browser's site data. Other browser tabs of the site follow
  changes through the `storage` event.

Two devices do not share what was read, and there is no "unread only" list or unread count on the server; those
would need the server to keep reading state.

## Sticky header

The header (`.masthead`) sticks to the top of the viewport. How much room it takes is declared in CSS rather than
measured:

- `--masthead-h` is the header's height with its 1px bottom border and without the safe area: 61px, 57px from 900px
  down and 53px from 760px down. `frame.css` sets it beside the header's other sizes and builds the header row's
  height from it.
- `--sticky-top` is `--masthead-h` plus the safe area above it (`--safe-top`): the height the header covers. It is
  registered with `@property` as a length, so `getComputedStyle(document.documentElement).getPropertyValue('--sticky-top')`
  returns the resolved value, such as `61px`.
- Anchor targets (floors, the reply box, panels) take it as their `scroll-margin-block-start`, plus 11px, sticky
  asides as their top offset, plus 15px, and the side navigation as its top offset.
- `site.js` (the reading-position tracker of thread pages) and `navigation.js` (scroll restoration of lists) read
  `--sticky-top` instead of measuring where the header ends. A browser without `@property` returns the declared
  `calc()`; the scripts then let the browser resolve it on a hidden probe element.

A layout whose sticky area is not the top header declares its own `--masthead-h` (or `--sticky-top`), and the
scripts and scroll margins follow. Under the `autohide-header` behavior module ("Behavior modules") `--sticky-top`
drops to the safe area while the header is away.
